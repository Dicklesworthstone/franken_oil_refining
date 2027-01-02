//! What a flare has to keep (BD-118.1): the quarters of an hour of 40 CFR 63.670 by hand, and a refinery's flare whose burning was measured.

use forl_stream::{ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken, UnitId};
use forl_unitops::flare::{
    BLOCK, Block, Flare, FlareError, Gas, HeatingValues, Limits, Minute, Verdict, fastest_ft_s,
};

/// The rule's numbers. `forl-rulebook` holds them with their dates, and this crate does not know it.
const RULE: Limits = Limits {
    zone_btu_scf: Some(270.0),
    dilution_btu_ft2: Some(22.0),
    tip_ft_s: Some([60.0, 400.0]),
    smoke_minutes: Some(5.0),
};
/// Atomic numbers with their counts.
type Formula = &'static [(u8, u16)];
/// A tip 16 inches wide, as Detroit's is, which burns 5,000 scf a minute without smoke (invented).
const SMOKELESS: f64 = 5_000.0;

fn flare(limits: Limits) -> Flare {
    let radius_ft = 8.0 / 12.0;
    let area = std::f64::consts::PI * radius_ft * radius_ft;
    Flare::new(area, Some(SMOKELESS), limits).unwrap()
}

/// 100 scf in a minute with 900 Btu in each, and so much steam.
fn minute(steam_scf: f64) -> Minute {
    Minute {
        vent: Gas {
            scf: 100.0,
            btu: 90_000.0,
        },
        steam_scf,
        pilot: Some(true),
        smoke: Some(false),
        ..Minute::default()
    }
}

fn judge(minutes: &[Minute]) -> Vec<Block> {
    flare(RULE).judge(minutes).unwrap()
}

fn value(verdict: &Verdict) -> f64 {
    verdict.limit().expect("a verdict on a number").value()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9 * b.abs().max(1.0), "{a} {b}");
}

fn kept(verdict: &Verdict) -> bool {
    matches!(verdict, Verdict::Kept(_))
}

fn broken(verdict: &Verdict) -> bool {
    matches!(verdict, Verdict::Broken(_))
}

#[test]
fn flare_nhv_cz_15_minute_block() {
    // 90,000 Btu in 300 scf, and in 350.
    let blocks = judge(&[[minute(200.0); BLOCK], [minute(250.0); BLOCK]].concat());
    assert!(kept(&blocks[0].zone) && broken(&blocks[1].zone));
    close(value(&blocks[0].zone), 300.0);
    close(value(&blocks[1].zone), 90_000.0 / 350.0);
    // Five minutes that alone would have 231 Btu in a cubic foot do not break a quarter of an hour that has 273.
    let mut mixed = [minute(200.0); BLOCK];
    mixed[..5].fill(minute(290.0));
    let one = judge(&mixed);
    assert!(kept(&one[0].zone));
    close(value(&one[0].zone), 1_350_000.0 / 4_950.0);
    // Premixed air thins the gas as steam does.
    let air = Minute {
        premixed_air_scf: 250.0,
        ..minute(0.0)
    };
    close(value(&judge(&[air; BLOCK])[0].zone), 90_000.0 / 350.0);
}

#[test]
fn a_short_release_and_an_open_quarter_are_not_judged() {
    let none = Minute {
        vent: Gas::default(),
        ..minute(0.0)
    };
    // Gas from minute 10 to 23: 14 minutes, over two quarters.
    let mut minutes = vec![none; 40];
    minutes[10..24].fill(minute(900.0));
    let blocks = judge(&minutes);
    assert_eq!(blocks.len(), 2, "the third quarter has ten minutes only");
    for block in &blocks {
        assert!(matches!(block.zone, Verdict::NotAsked(_)));
        assert!(matches!(block.tip, Verdict::NotAsked(_)));
        assert!(kept(&block.pilot));
    }
    // One minute more, and both quarters are judged by what flowed in them.
    minutes[24] = minute(900.0);
    for block in judge(&minutes) {
        assert!(broken(&block.zone));
        close(value(&block.zone), 90.0);
    }
    let empty = judge(&[none; BLOCK]);
    assert!(empty[0].limits().next().is_none());
}

#[test]
fn flare_nhv_dil_applicable_case() {
    let around = |perimeter_air_scf| {
        let one = Minute {
            perimeter_air_scf,
            ..minute(0.0)
        };
        let block = judge(&[one; BLOCK]).remove(0);
        // Air around the flame does not thin the gas that comes out of the tip.
        close(value(&block.zone), 900.0);
        block.dilution
    };
    // The tip is 4/3 ft wide.
    let [thin, thick] = [around(6_000.0), around(4_000.0)];
    assert!(broken(&thin) && kept(&thick));
    close(value(&thin), 120_000.0 / 6_100.0);
    close(value(&thick), 120_000.0 / 4_100.0);
    assert!(matches!(around(0.0), Verdict::NotAsked(_)));
}

#[test]
fn flare_pilot_loss() {
    let mut minutes = [minute(0.0); 2 * BLOCK];
    minutes[20].pilot = Some(false);
    let blocks = judge(&minutes);
    assert!(kept(&blocks[0].pilot) && broken(&blocks[1].pilot));
    close(value(&blocks[1].pilot), 1.0);
    // Nobody looked at the pilot for a minute. That is no flame, and no loss of one either. A loss that was seen stays one.
    minutes[0].pilot = None;
    minutes[21].pilot = None;
    let blocks = judge(&minutes);
    assert!(matches!(blocks[0].pilot, Verdict::Unknown(_)));
    assert!(broken(&blocks[1].pilot));
    // Without gas the rule does not ask for the pilot.
    minutes[20].vent = Gas::default();
    minutes[21].vent = Gas::default();
    assert!(kept(&judge(&minutes)[1].pilot));
}

#[test]
fn flare_visible_emissions_case() {
    // Three minutes of smoke in the first quarter and three in the second: the two hours that end in the second one hold six.
    let mut minutes = [minute(0.0); 10 * BLOCK];
    for at in [2, 3, 4, 20, 21, 22] {
        minutes[at].smoke = Some(true);
    }
    let seen: Vec<_> = judge(&minutes)
        .iter()
        .map(|block| (value(&block.smoke), kept(&block.smoke)))
        .collect();
    let six = (6.0, false);
    // The last two hours that still hold the smoke of minute 2 end with minute 121, in the ninth quarter.
    let expected = [
        (3.0, true),
        six,
        six,
        six,
        six,
        six,
        six,
        six,
        six,
        (3.0, true),
    ];
    assert_eq!(seen, expected);
    // So much gas that the flare is not built to burn without smoke, for which the rule asks neither smoke nor velocity.
    let large = Minute {
        vent: Gas {
            scf: SMOKELESS,
            btu: SMOKELESS * 900.0,
        },
        smoke: Some(true),
        ..minute(0.0)
    };
    let block = &judge(&[large; BLOCK])[0];
    assert!(matches!(block.smoke, Verdict::NotAsked(_)));
    assert!(matches!(block.tip, Verdict::NotAsked(_)));
    assert!(kept(&block.zone));
}

#[test]
fn a_richer_gas_may_leave_faster() {
    let range = [60.0, 400.0];
    close(fastest_ft_s(270.0, range), 60.0);
    close(fastest_ft_s(600.0, range), 10_f64.powf(1_812.0 / 850.0));
    close(fastest_ft_s(1_000.0, range), 400.0);
    // A tip so small that the same gas leaves it with exactly 60 ft/s. The rule wants less.
    let poor = Minute {
        vent: Gas {
            scf: 3_600.0,
            btu: 3_600.0 * 280.0,
        },
        ..minute(0.0)
    };
    let at = |square_feet: f64| {
        let flare = Flare::new(square_feet, Some(SMOKELESS), RULE).unwrap();
        flare.judge(&[poor; BLOCK]).unwrap().remove(0).tip
    };
    let [even, wider] = [at(1.0), at(1.0625)];
    close(value(&even), 60.0);
    assert!(broken(&even) && kept(&wider));
}

/// Whoever forgets a limit, or cannot measure, is told so and gets no "kept".
#[test]
fn what_is_missing_is_unknown() {
    let minutes = [Minute {
        perimeter_air_scf: 10.0,
        pilot: None,
        smoke: None,
        ..minute(0.0)
    }; BLOCK];
    let unknown = |block: &Block| {
        let all = block.verdicts();
        all.map(|one| matches!(one, Verdict::Unknown(_)))
    };
    let none = flare(Limits::default()).judge(&minutes).unwrap();
    assert_eq!(unknown(&none[0]), [true; 5]);
    let ruled = flare(RULE).judge(&minutes).unwrap();
    assert_eq!(unknown(&ruled[0]), [false, false, false, true, true]);
    // How much gas burns without smoke is a number of the flare and not of the rule. Without it a slow gas still keeps the limit, and of a fast one nobody knows
    // whether the rule asks.
    let silent = |square_feet: f64| {
        let flare = Flare::new(square_feet, None, RULE).unwrap();
        unknown(&flare.judge(&minutes).unwrap()[0])
    };
    assert_eq!(silent(1.0), [false, false, false, true, true]);
    assert_eq!(silent(1e-3), [false, false, true, true, true]);
}

#[test]
fn each_limit_is_a_passport_of_the_flare() {
    let minutes = [Minute {
        perimeter_air_scf: 10.0,
        ..minute(0.0)
    }; BLOCK];
    let unit = UnitId::parse("SITE-000007/FLARE-1").unwrap();
    let blocks = judge(&minutes);
    let names: Vec<_> = blocks[0]
        .limits()
        .map(|limit| limit.passport(&unit).unwrap().to_string())
        .collect();
    let expected = [
        "nhv-cz",
        "nhv-dil",
        "tip-velocity",
        "pilot-out",
        "visible-emissions",
    ];
    assert_eq!(
        names,
        expected.map(|name| format!("PP-SITE-000007-FLARE-1-{name}"))
    );
}

/// Steam up to the most that a gas bears, and gas burned along where there is more: both end exactly at the limit.
#[test]
fn steam_beyond_the_most_costs_gas() {
    let gas = minute(0.0).vent;
    let most = gas.most_steam_scf(270.0);
    close(most, 90_000.0 / 270.0 - 100.0);
    close(gas.supplement_scf(most, 896.0, 270.0).unwrap(), 0.0);
    let more = gas.supplement_scf(500.0, 896.0, 270.0).unwrap();
    close(more, (270.0 * 600.0 - 90_000.0) / (896.0 - 270.0));
    let all = gas
        + Gas {
            scf: more,
            btu: more * 896.0,
        };
    close(all.btu / (all.scf + 500.0), 270.0);
    // A gas that is itself too poor helps nobody, and a gas that burns badly alone bears no steam.
    assert_eq!(gas.supplement_scf(500.0, 270.0, 270.0), None);
    close(gas.most_steam_scf(1_000.0), 0.0);
}

#[test]
fn a_gas_is_counted_by_its_molecules() {
    let state = ReferenceKind::parse("fixture").unwrap();
    let rows: [(u32, &str, Formula); 3] = [
        (0, "CH4", &[(1, 4), (6, 1)]),
        (1, "N2", &[(7, 2)]),
        (2, "H2S", &[(1, 2), (16, 1)]),
    ];
    let slots = rows.map(|(ix, name, atoms)| {
        let kind = ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: state.clone(),
        };
        (ComponentIx(ix), kind)
    });
    let of = DependencyRef {
        kind: state.clone(),
        digest: Digest32::of("flare", b"layout"),
    };
    let layout = ComponentLayout::new(of, slots.into()).unwrap();
    // A pound-mole is 453.59237 mol. Three parts of methane and one of nitrogen.
    let amounts = [(0, 340_194_278, -500), (1, 113_398_092, 500)];
    let amounts = amounts.map(|(ix, umol, carry_nmol)| {
        let amount = MaterialAmount::Species { umol, carry_nmol };
        (ComponentIx(ix), amount)
    });
    let stream = StreamInventory::new(&layout, amounts, []).unwrap();
    let values = HeatingValues::new([(ComponentIx(0), 896.0), (ComponentIx(1), 0.0)]).unwrap();
    let gas = Gas::of(&stream, &values).unwrap();
    assert!((gas.scf - 385.3).abs() < 1e-5, "{gas:?}");
    assert!((gas.btu_scf().unwrap() - 672.0).abs() < 1e-5, "{gas:?}");
    // Of 1.4 micromoles no part is lost.
    let little = MaterialAmount::Species {
        umol: 1,
        carry_nmol: 400,
    };
    let little = StreamInventory::new(&layout, [(ComponentIx(0), little)], []).unwrap();
    let scf = Gas::of(&little, &values).unwrap().scf;
    assert!((scf / (1.4e-6 / 453.592_37 * 385.3) - 1.0).abs() < 1e-9);
    // Hydrogen sulfide has a value in the rule, and nobody gave it here.
    let one = MaterialAmount::Species {
        umol: 1,
        carry_nmol: 0,
    };
    let sour = StreamInventory::new(&layout, [(ComponentIx(2), one)], []).unwrap();
    let error = Gas::of(&sour, &values).unwrap_err();
    assert_eq!(error, FlareError::NoHeatingValue(ComponentIx(2)));
    assert_eq!(error.refusal_code(), Some(106));
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let error = HeatingValues::new([(ComponentIx(0), bad)]).unwrap_err();
        assert_eq!(error.refusal_code(), Some(902));
        assert!(Flare::new(bad, None, RULE).is_err());
        assert!(Flare::new(1.0, Some(bad), RULE).is_err());
        assert!(flare(RULE).judge(&[minute(bad)]).is_err());
    }
    assert!(Flare::new(0.0, None, RULE).is_err());
}

/// Marathon's flare in Detroit, July 2010. An infrared spectrometer on the ground saw how much of the gas burned.
#[test]
fn the_rule_parts_the_runs_of_a_real_flare() {
    let text = include_str!("../../../tests/fixtures/bd_118_1/detroit_flare.tsv");
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let names: Vec<_> = lines.next().unwrap().split('\t').collect();
    let mut least = [[f64::INFINITY; 2]; 3];
    let mut most_below = 0.0_f64;
    let mut counted = [0; 2];
    for line in lines {
        let cells: Vec<_> = line.split('\t').collect();
        let cell = |name| cells[names.iter().position(|one| *one == name).unwrap()];
        let number = |name| cell(name).parse::<f64>().unwrap();
        let steam_scf = number("steam_lb_lb") * number("lb_lbmol") / 18.02;
        // In the report hydrogen gives what it gives, 274 Btu/scf. The rule counts it with 1,212.
        let hydrogen = number("hydrogen_btu_scf") / 274.0;
        let zone = |btu| {
            let vent = Gas { scf: 1.0, btu };
            let one = Minute {
                vent,
                steam_scf,
                ..Minute::default()
            };
            judge(&[one; BLOCK])[0].zone.clone()
        };
        if cell("burned_percent") == "-" {
            let (of, printed) = (value(&zone(number("btu_scf"))), number("zone_btu_scf"));
            println!("told {} {of:.0} Btu/scf, printed {printed}", cell("run"));
            // The steam is the ratio that was aimed at, and the report counts pilot gas as well. Run E5-1 cannot have had that steam.
            let apart = if cell("run") == "E5-1" { 47.0 } else { 12.0 };
            assert!((printed - of).abs() < apart, "{line}: {of}");
            counted[1] += 1;
            continue;
        }
        let verdict = zone(number("btu_scf") + 938.0 * hydrogen);
        let burned = number("burned_percent");
        let series = "ABC".find(&cell("run")[..1]).unwrap();
        let place = &mut least[series][usize::from(!kept(&verdict))];
        *place = place.min(burned);
        if !kept(&verdict) {
            most_below = most_below.max(burned);
        }
        counted[0] += 1;
    }
    assert_eq!(counted, [34, 6]);
    println!(
        "told least burned, kept and not, by series: {least:?}; most burned of those not kept: {most_below}"
    );
    println!(
        r#"case {{"runs":{},"own_gas_kept_least":{},"own_gas_broken_most":{most_below},"propylene_kept_least":{}}}"#,
        counted[0], least[0][0], least[2][0]
    );
    // The refinery's own gas: the limit parts well from badly. 98 in 100, which the twin's flares burn, is what a flare does that keeps well away from it.
    assert_eq!(least[0], [96.7, 81.3]);
    assert_eq!(most_below, 95.2);
    // With fuel gas and with propylene every run kept the limit, and the propylene did not burn well for that.
    assert_eq!(least[1][0], 94.6);
    assert_eq!(least[2][0], 91.5);
    assert!(least[1][1].is_infinite() && least[2][1].is_infinite());
}
