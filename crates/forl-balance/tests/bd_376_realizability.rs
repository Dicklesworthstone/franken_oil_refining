use forl_balance::realizability::{
    MolecularCertificate, MolecularSolution, RealizabilityCheck, WitnessError,
};
use forl_basis::{
    ComponentIx, ComponentKind, ComponentLayout,
    realizability::{
        FailedConstraint, MolecularTarget, Realizability, RealizabilityOracle,
        RealizabilityWitness, SubaccountBound,
    },
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

const CANDIDATES: &[ComponentIx] = &[ComponentIx(1), ComponentIx(3)];

fn layout() -> ComponentLayout {
    let reference = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("test.formula", b"hydrocarbons"),
    };
    let gas = |token, h, c| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: vec![(1, h), (6, c)].into(),
        standard_state: ReferenceKind::parse("gas").unwrap(),
    };
    ComponentLayout::new(
        reference,
        vec![
            (ComponentIx(1), gas("CH4", 4, 1)),
            (ComponentIx(3), gas("C2H6", 6, 2)),
        ],
    )
    .unwrap()
}

#[test]
fn realizability_requires_nonnegative_integral_species_and_exact_atom_totals() {
    use RealizabilityWitness::*;
    let layout = layout();
    // Enumerate all H targets at fixed C=10. Use the integer, separating,
    // or lattice witness from the plan, then deliberately corrupt each one.
    for h in 0..=50i64 {
        let target = MolecularTarget {
            candidates: CANDIDATES,
            atoms: &[(1, h), (6, 10)],
            bounds: &[],
        };
        let verify = |w| RealizabilityCheck.verify(&layout, &target, w);
        if !(30..=40).contains(&h) {
            let y: &[(u8, i64)] = if h < 30 {
                &[(1, 1), (6, -3)]
            } else {
                &[(1, -1), (6, 4)]
            };
            assert_eq!(
                verify(Separation {
                    elements: y,
                    bounds: &[]
                })
                .unwrap(),
                Realizability::NotRealizable
            );
        } else if h % 2 != 0 {
            assert_eq!(
                verify(Lattice {
                    elements: &[(1, 1)],
                    modulus: 2
                })
                .unwrap(),
                Realizability::NotRealizable
            );
        } else {
            let ethane = (40 - h) / 2;
            let quantities = [10 - 2 * ethane, ethane];
            assert_eq!(
                RealizabilityCheck
                    .verify(&layout, &target, Composition(&quantities))
                    .unwrap(),
                Realizability::Realizable
            );
        }
        assert!(verify(Composition(&[-10, 10])).is_err());
        assert!(
            verify(Separation {
                elements: &[],
                bounds: &[]
            })
            .is_err()
        );
        assert!(
            verify(Lattice {
                elements: &[(1, 1)],
                modulus: 1
            })
            .is_err()
        );
    }
}

#[test]
fn subaccount_bound_can_rule_out_an_atom_balanced_composition() {
    use RealizabilityWitness::*;
    let layout = layout();
    // H=40 and C=10 uniquely require 10 methane. Add the bound methane <= 9.
    let bounds = [SubaccountBound {
        coefficients: &[1, 0],
        maximum: 9,
    }];
    let target = MolecularTarget {
        candidates: CANDIDATES,
        atoms: &[(1, 40), (6, 10)],
        bounds: &bounds,
    };
    let verify = |w| RealizabilityCheck.verify(&layout, &target, w);
    assert!(matches!(
        verify(Composition(&[10, 0])),
        Err(WitnessError::InvalidWitness)
    ));
    assert_eq!(
        verify(Separation {
            elements: &[(1, -1), (6, 3)],
            bounds: &[1]
        })
        .unwrap(),
        Realizability::NotRealizable
    );
    assert!(
        verify(Separation {
            elements: &[(1, -1), (6, 3)],
            bounds: &[-1]
        })
        .is_err()
    );
    assert!(
        verify(Separation {
            elements: &[(1, -1), (6, 3)],
            bounds: &[0]
        })
        .is_err()
    );
}

#[test]
fn solver_reconstructs_large_hydrocarbons_and_generates_checkable_exclusions() {
    use forl_balance::realizability::MolecularSolution::*;
    let layout = layout();
    for h in 0..=50 {
        let target = MolecularTarget {
            candidates: CANDIDATES,
            atoms: &[(1, h), (6, 10)],
            bounds: &[],
        };
        let outcome = RealizabilityCheck.solve(&layout, &target, 0).unwrap();
        if (30..=40).contains(&h) && h % 2 == 0 {
            let ethane = (40 - h) / 2;
            assert_eq!(outcome, Composition(vec![10 - 2 * ethane, ethane]));
        } else {
            let Impossible(certificate) = outcome else {
                panic!("missing exclusion for H={h}");
            };
            assert_eq!(
                RealizabilityCheck
                    .verify(&layout, &target, certificate.witness())
                    .unwrap(),
                Realizability::NotRealizable
            );
        }
    }
    let n = i64::MAX / 10;
    let target = MolecularTarget {
        candidates: CANDIDATES,
        atoms: &[(1, 10 * n), (6, 3 * n)],
        bounds: &[],
    };
    assert_eq!(
        RealizabilityCheck.solve(&layout, &target, 0).unwrap(),
        Composition(vec![n, n])
    );
    let bounds = [SubaccountBound {
        coefficients: &[0, 1],
        maximum: n - 1,
    }];
    let limited = MolecularTarget {
        bounds: &bounds,
        ..target
    };
    assert!(matches!(
        RealizabilityCheck.solve(&layout, &limited, 0).unwrap(),
        Impossible(_)
    ));
}

fn layout_hydrogen(counts: &[u16]) -> ComponentLayout {
    let slots = counts
        .iter()
        .enumerate()
        .map(|(i, &count)| {
            let token = SpeciesToken::parse(&format!("H{count}")).unwrap();
            (
                ComponentIx(i as u32),
                ComponentKind::DefinedSpecies {
                    species: token,
                    atoms: vec![(1, count)].into(),
                    standard_state: ReferenceKind::parse("gas").unwrap(),
                },
            )
        })
        .collect();
    ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("test").unwrap(),
            digest: Digest32::of("test.formulas", b"hydrogen"),
        },
        slots,
    )
    .unwrap()
}

#[test]
fn dependent_formulas_find_a_large_bounded_lattice_solution_without_box_search() {
    use forl_balance::realizability::MolecularSolution::*;
    let layout = layout_hydrogen(&[2, 3]);
    let candidates = [ComponentIx(0), ComponentIx(1)];
    // 2x+3y=8e18. Require x>=1e18 and x<=1e18+3; smallest feasible x=1e18.
    let n = 1_000_000_000_000_000_000i64;
    let bounds = [
        SubaccountBound {
            coefficients: &[-1, 0],
            maximum: -n,
        },
        SubaccountBound {
            coefficients: &[1, 0],
            maximum: n + 3,
        },
    ];
    let target = MolecularTarget {
        candidates: &candidates,
        atoms: &[(1, 8 * n)],
        bounds: &bounds,
    };
    assert_eq!(
        RealizabilityCheck.solve(&layout, &target, 0).unwrap(),
        Composition(vec![n, 2 * n])
    );
}

/// A bound that every composition meets exactly is no reason to refuse one.
#[test]
fn a_bound_that_is_just_met_excludes_nothing() {
    use forl_balance::realizability::MolecularSolution::*;
    let layout = layout_hydrogen(&[2, 4]);
    let candidates = [ComponentIx(0), ComponentIx(1)];
    // 2x+4y=20, so x+2y is 10 for all of them.
    let solve = |maximum, points| {
        let bounds = [SubaccountBound {
            coefficients: &[1, 2],
            maximum,
        }];
        let target = MolecularTarget {
            candidates: &candidates,
            atoms: &[(1, 20)],
            bounds: &bounds,
        };
        RealizabilityCheck.solve(&layout, &target, points).unwrap()
    };
    assert_eq!(solve(10, 0), Composition(vec![0, 5]));
    assert!(matches!(solve(9, 100), Impossible(_)));
}

/// Two species and three elements: the third element can contradict the first two. The bound is far away and must
/// not get into the proof.
#[test]
fn a_third_element_excludes_a_mixture_that_two_elements_allow() {
    use forl_balance::realizability::MolecularSolution::*;
    let reference = || DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("test.formula", b"alcohols"),
    };
    let alcohol = |token, c, h| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: vec![(1, h), (6, c), (8, 1)].into(),
        standard_state: ReferenceKind::parse("liquid").unwrap(),
    };
    let layout = ComponentLayout::new(
        reference(),
        vec![
            (ComponentIx(1), alcohol("CH4O", 1, 4)),
            (ComponentIx(3), alcohol("C2H6O", 2, 6)),
        ],
    )
    .unwrap();
    let bounds = [SubaccountBound {
        coefficients: &[1, 1],
        maximum: 1000,
    }];
    let solve = |[h, c, o]: [i64; 3]| {
        let target = MolecularTarget {
            candidates: CANDIDATES,
            atoms: &[(1, h), (6, c), (8, o)],
            bounds: &bounds,
        };
        RealizabilityCheck.solve(&layout, &target, 0).unwrap()
    };
    assert_eq!(solve([10, 3, 2]), Composition(vec![1, 1]));
    // Too little and too much oxygen, then too little and too much hydrogen for the carbon.
    for atoms in [[10, 3, 1], [10, 3, 3], [2, 1, 1], [8, 1, 1]] {
        assert!(matches!(solve(atoms), Impossible(_)), "{atoms:?}");
    }
}

/// The only possible amount may lie right on its bound. One less is too tight.
#[test]
fn a_single_species_may_meet_its_bound_exactly() {
    use forl_balance::realizability::MolecularSolution::*;
    let layout = layout_hydrogen(&[2]);
    let solve = |maximum| {
        let bounds = [SubaccountBound {
            coefficients: &[1],
            maximum,
        }];
        let target = MolecularTarget {
            candidates: &[ComponentIx(0)],
            atoms: &[(1, 4)],
            bounds: &bounds,
        };
        RealizabilityCheck.solve(&layout, &target, 0).unwrap()
    };
    assert_eq!(solve(2), Composition(vec![2]));
    assert!(matches!(solve(1), Impossible(_)));
}

/// Two species that share their only element: the bounds move the answer along the line, up from the smallest x.
#[test]
fn bounds_pick_a_later_point_on_the_line_without_a_search() {
    use forl_balance::realizability::MolecularSolution::*;
    let layout = layout_hydrogen(&[2, 3]);
    let candidates = [ComponentIx(0), ComponentIx(1)];
    let solve = |hydrogen, coefficients: &[i64], maximum| {
        let target = MolecularTarget {
            candidates: &candidates,
            atoms: &[(1, hydrogen)],
            bounds: &[SubaccountBound {
                coefficients,
                maximum,
            }],
        };
        RealizabilityCheck.solve(&layout, &target, 0).unwrap()
    };
    // 2x + 3y = 12 with y <= 2, not (0, 4).
    assert_eq!(solve(12, &[0, 1], 2), Composition(vec![3, 2]));
    // 2x + 3y = 10 with 2x >= 10, not (2, 2).
    assert_eq!(solve(10, &[-2, 0], -10), Composition(vec![5, 0]));
}

#[test]
fn a_target_with_negative_atoms_or_a_species_twice_is_refused() {
    let layout = layout_hydrogen(&[2, 3]);
    let solve = |candidates: &[ComponentIx], hydrogen| {
        let target = MolecularTarget {
            candidates,
            atoms: &[(1, hydrogen)],
            bounds: &[],
        };
        RealizabilityCheck.solve(&layout, &target, 100)
    };
    let [a, b] = [ComponentIx(0), ComponentIx(1)];
    assert!(solve(&[a, b], 5).is_ok());
    for (candidates, hydrogen) in [([a, b], -5), ([a, a], 4), ([b, a], 5)] {
        assert!(matches!(
            solve(&candidates, hydrogen),
            Err(WitnessError::InvalidTarget)
        ));
    }
}

/// Two H2 make H4, and H2 with H3 makes H5. Neither a bound that is only met nor a common divisor of one side disproves that.
#[test]
fn a_proof_against_a_mixture_that_exists_is_refused() {
    use RealizabilityWitness::*;
    let verify = |counts: &[u16], hydrogen, maximum, witness| {
        let candidates: Vec<_> = (0..counts.len() as u32).map(ComponentIx).collect();
        let target = MolecularTarget {
            candidates: &candidates,
            atoms: &[(1, hydrogen)],
            bounds: &[SubaccountBound {
                coefficients: &vec![1; counts.len()],
                maximum,
            }],
        };
        RealizabilityCheck.verify(&layout_hydrogen(counts), &target, witness)
    };
    let even = || Lattice {
        elements: &[(1, 1)],
        modulus: 2,
    };
    assert!(verify(&[2, 4], 5, 9, even()).is_ok());
    assert!(verify(&[2, 3], 5, 9, even()).is_err());
    assert!(verify(&[2], 4, 9, even()).is_err());
    let hydrogen = FailedConstraint::Element(1);
    let rows = [hydrogen, hydrogen, FailedConstraint::Bound(0)];
    assert!(verify(&[2], 4, 1, Enumeration(&rows)).is_ok());
    assert!(verify(&[2], 4, 2, Enumeration(&rows)).is_err());
}

/// Each of these needs no search, and the proof names what is wrong and nothing else.
#[test]
fn the_solver_gives_the_shortest_proof_without_a_search() {
    let refuted = |layout: &ComponentLayout, candidates: &[u32], atoms, bounds: &[_]| {
        let candidates: Vec<_> = candidates.iter().copied().map(ComponentIx).collect();
        let target = MolecularTarget {
            candidates: &candidates,
            atoms,
            bounds,
        };
        match RealizabilityCheck.solve(layout, &target, 0).unwrap() {
            MolecularSolution::Impossible(proof) => proof,
            other => panic!("{other:?}"),
        }
    };
    let separation = |elements: &[(u8, i64)], bounds: &[i64]| MolecularCertificate::Separation {
        elements: elements.to_vec(),
        bounds: bounds.to_vec(),
    };
    // Methane with too little carbon and with too much.
    assert_eq!(
        refuted(&layout(), &[1], &[(1, 8), (6, 1)], &[]),
        separation(&[(1, -1), (6, 4)], &[])
    );
    assert_eq!(
        refuted(&layout(), &[1], &[(1, 4), (6, 2)], &[]),
        separation(&[(1, 1), (6, -4)], &[])
    );
    // Two H2, where one bound allows one and the other a hundred.
    let bounds = [1, 100].map(|maximum| SubaccountBound {
        coefficients: &[1],
        maximum,
    });
    assert_eq!(
        refuted(&layout_hydrogen(&[2]), &[0], &[(1, 4)], &bounds),
        separation(&[(1, -1)], &[2, 0])
    );
    // Carbon that no species has, and an odd count from even ones.
    let even = layout_hydrogen(&[2, 4]);
    assert_eq!(
        refuted(&even, &[0, 1], &[(1, 4), (6, 1)], &[]),
        separation(&[(6, -1)], &[])
    );
    assert_eq!(
        refuted(&even, &[0, 1], &[(1, 5)], &[]),
        MolecularCertificate::Lattice {
            elements: vec![(1, 1)],
            modulus: 2
        }
    );
}

/// Element 118 is the last one.
#[test]
fn atoms_of_an_unknown_element_are_refused() {
    let layout = layout_hydrogen(&[2]);
    for z in [0, 119] {
        let target = |atoms| MolecularTarget {
            candidates: &[ComponentIx(0)],
            atoms,
            bounds: &[],
        };
        let (unknown, weights) = ([(z, 1)], [(z, -1)]);
        assert!(matches!(
            RealizabilityCheck.solve(&layout, &target(&unknown), 0),
            Err(WitnessError::InvalidTarget)
        ));
        let forged = RealizabilityWitness::Separation {
            elements: &weights,
            bounds: &[],
        };
        assert!(matches!(
            RealizabilityCheck.verify(&layout, &target(&[(1, 3)]), forged),
            Err(WitnessError::InvalidWitness)
        ));
    }
}

/// Two molecules of H2 are four atoms and stay below the bound of five. A weight of -1 on that bound would prove
/// them impossible: 1*2 - 1 >= 0 for the molecule, 1*4 - 5 < 0 for the mixture.
#[test]
fn a_negative_weight_on_a_bound_proves_nothing() {
    let layout = layout_hydrogen(&[2]);
    let bounds = [SubaccountBound {
        coefficients: &[1],
        maximum: 5,
    }];
    let target = MolecularTarget {
        candidates: &[ComponentIx(0)],
        atoms: &[(1, 4)],
        bounds: &bounds,
    };
    let verify =
        |witness: RealizabilityWitness| RealizabilityCheck.verify(&layout, &target, witness);
    assert_eq!(
        verify(RealizabilityWitness::Composition(&[2])).unwrap(),
        Realizability::Realizable
    );
    let forged = RealizabilityWitness::Separation {
        elements: &[(1, 1)],
        bounds: &[-1],
    };
    assert!(matches!(verify(forged), Err(WitnessError::InvalidWitness)));
}

/// 2x + 3y + 5z = 4 has six points to look at. Six are enough to prove that none fits, five are not.
#[test]
fn a_search_that_just_covers_every_point_is_a_proof() {
    use forl_balance::realizability::{MolecularCertificate, MolecularSolution::*};
    let layout = layout_hydrogen(&[2, 3, 5]);
    let candidates = [ComponentIx(0), ComponentIx(1), ComponentIx(2)];
    // Only x = 2 has four atoms, and the bound forbids it.
    let bounds = [SubaccountBound {
        coefficients: &[1, 1, -1],
        maximum: 1,
    }];
    let target = MolecularTarget {
        candidates: &candidates,
        atoms: &[(1, 4)],
        bounds: &bounds,
    };
    let solve = |points| RealizabilityCheck.solve(&layout, &target, points).unwrap();
    assert_eq!(solve(5), SearchLimit { points_tested: 5 });
    let Impossible(MolecularCertificate::Enumeration(rows)) = solve(6) else {
        panic!("six points are all there are");
    };
    assert_eq!(rows.len(), 6);
}

#[test]
fn bounded_general_reconstruction_matches_exhaustive_counts_and_rejects_forged_records() {
    use forl_balance::realizability::{MolecularCertificate, MolecularSolution::*};
    use forl_basis::realizability::FailedConstraint;
    let layout = layout_hydrogen(&[2, 3, 5]);
    let candidates = [ComponentIx(0), ComponentIx(1), ComponentIx(2)];
    for h in 0..=13 {
        for limit in -1..=3 {
            let bounds = [SubaccountBound {
                coefficients: &[1, 1, -1],
                maximum: limit,
            }];
            let target = MolecularTarget {
                candidates: &candidates,
                atoms: &[(1, h)],
                bounds: &bounds,
            };
            let feasible = (0..=h / 2).any(|x| {
                (0..=h / 3)
                    .any(|y| (0..=h / 5).any(|z| 2 * x + 3 * y + 5 * z == h && x + y - z <= limit))
            });
            match RealizabilityCheck.solve(&layout, &target, 1000).unwrap() {
                Composition(v) => {
                    assert!(feasible);
                    assert_eq!(
                        RealizabilityCheck
                            .verify(&layout, &target, RealizabilityWitness::Composition(&v))
                            .unwrap(),
                        Realizability::Realizable
                    );
                }
                Impossible(MolecularCertificate::Enumeration(rows)) => {
                    assert!(!feasible);
                    let verify = |r: &[FailedConstraint]| {
                        RealizabilityCheck.verify(
                            &layout,
                            &target,
                            RealizabilityWitness::Enumeration(r),
                        )
                    };
                    assert_eq!(verify(&rows).unwrap(), Realizability::NotRealizable);
                    assert!(verify(&rows[..rows.len() - 1]).is_err());
                    let mut forged = rows;
                    // Zero atoms of element 118 are asked for and there. The others are no elements.
                    for z in [118, 119, 0] {
                        forged[0] = FailedConstraint::Element(z);
                        assert!(verify(&forged).is_err());
                    }
                }
                other => panic!("unexpected bounded outcome {other:?}"),
            }
        }
    }
    let target = MolecularTarget {
        candidates: &candidates,
        atoms: &[(1, 11)],
        bounds: &[],
    };
    assert_eq!(
        RealizabilityCheck.solve(&layout, &target, 1).unwrap(),
        SearchLimit { points_tested: 1 }
    );
}

#[test]
fn singleton_solver_certifies_huge_infeasible_targets_with_zero_search_budget() {
    use forl_balance::realizability::MolecularSolution::*;
    let checker = RealizabilityCheck;
    let layout = layout();
    let only_methane = [ComponentIx(1)];
    let n = 1_000_000_000_000_000_000i64;

    // A unique atom-balanced amount must be reconstructed without searching.
    let exact = MolecularTarget {
        candidates: &only_methane,
        atoms: &[(1, 4 * n), (6, n)],
        bounds: &[],
    };
    assert_eq!(
        checker.solve(&layout, &exact, 0).unwrap(),
        Composition(vec![n])
    );

    // Hydrogen and carbon disagree on that unique amount. A separating
    // hyperplane, not SearchLimit, must prove infeasibility.
    let inconsistent = MolecularTarget {
        atoms: &[(1, 4 * n), (6, n + 1)],
        ..exact
    };
    let Impossible(certificate) = checker.solve(&layout, &inconsistent, 0).unwrap() else {
        panic!("singleton atom mismatch must have a certificate");
    };
    assert_eq!(
        checker
            .verify(&layout, &inconsistent, certificate.witness())
            .unwrap(),
        Realizability::NotRealizable
    );

    // A cap below the uniquely determined amount is also conclusive.
    let bounds = [SubaccountBound {
        coefficients: &[1],
        maximum: n - 1,
    }];
    let capped = MolecularTarget {
        bounds: &bounds,
        ..exact
    };
    let Impossible(certificate) = checker.solve(&layout, &capped, 0).unwrap() else {
        panic!("singleton capacity violation must have a certificate");
    };
    assert_eq!(
        checker
            .verify(&layout, &capped, certificate.witness())
            .unwrap(),
        Realizability::NotRealizable
    );
}

/// Ten carbons and thirty hydrogens are five ethanes and nothing else. With room for four of them there is no mixture, and y = (-10, 3) for carbon and
/// hydrogen with z = 2 for the bound proves it.
#[test]
fn a_bound_of_four_ethanes_excludes_the_only_mixture() {
    use RealizabilityWitness::*;
    let layout = layout();
    let bounds = [SubaccountBound {
        coefficients: &[0, 1],
        maximum: 4,
    }];
    let free = MolecularTarget {
        candidates: CANDIDATES,
        atoms: &[(1, 30), (6, 10)],
        bounds: &[],
    };
    let bounded = MolecularTarget {
        bounds: &bounds,
        ..free
    };
    let check =
        |target: &MolecularTarget<'_>, witness| RealizabilityCheck.verify(&layout, target, witness);
    assert_eq!(
        check(&free, Composition(&[0, 5])).unwrap(),
        Realizability::Realizable
    );
    assert!(matches!(
        check(&bounded, Composition(&[0, 5])),
        Err(WitnessError::InvalidWitness)
    ));
    // Methane: 4 x 3 - 10 = 2. Ethane: 6 x 3 - 2 x 10 + 2 = 0. The target: 30 x 3 - 10 x 10 + 2 x 4 = -2.
    let elements = &[(1, 3), (6, -10)];
    let proof = |bounds| Separation { elements, bounds };
    assert_eq!(
        check(&bounded, proof(&[2])).unwrap(),
        Realizability::NotRealizable
    );
    // Without the bound's share ethane stands at -2, so the same y proves nothing.
    assert!(check(&bounded, proof(&[0])).is_err());
    assert!(check(&free, proof(&[])).is_err());

    let solve = |target| RealizabilityCheck.solve(&layout, target, 0).unwrap();
    assert_eq!(solve(&free), MolecularSolution::Composition(vec![0, 5]));
    let MolecularSolution::Impossible(certificate) = solve(&bounded) else {
        panic!("five ethanes went where four fit");
    };
    assert_eq!(
        check(&bounded, certificate.witness()).unwrap(),
        Realizability::NotRealizable
    );
}
