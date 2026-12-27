//! RC-51: the day on which a wash pays, from an exchanger's own thermometers.
#[allow(dead_code)]
#[path = "../examples/wash_day.rs"]
mod wash_day;

use forl_unitops::fouling::preheat::{OilFlow, PreheatExchanger};
use wash_day::{
    CAMPAIGNS, Money, Reading, Told, Unread, average_on, campaign, hindsight, judge, put_off_usd,
    read,
};

fn money(wash_usd: f64, fuel_usd_gj: f64) -> Money {
    Money {
        wash_usd,
        fuel_usd_gj,
        ..Money::default()
    }
}

fn said(told: &[Told]) -> Option<f64> {
    told.iter().find(|t| t.wash).map(|t| t.day)
}

fn near(a: f64, b: f64, part: f64) -> bool {
    (a - b).abs() <= part * b.abs()
}

/// The figures come from a program in Python that takes nothing from FORL (evidence/RC-51/second.py).
#[test]
fn three_real_campaigns_are_judged_as_a_second_program_judges_them() {
    // Wash and fuel in dollars; then for each campaign the day of the rule, the best day, its cost a day and that of the records' last day.
    type Row = (f64, f64, [(Option<f64>, u32, f64, f64); 3]);
    let rows: [Row; 4] = [
        (
            55_300.0,
            4.0,
            [
                (Some(172.0), 172, 706.7581, 839.8551),
                (Some(185.0), 185, 1_076.769_2, 1_261.307_8),
                (Some(148.0), 148, 647.2312, 745.2219),
            ],
        ),
        (
            55_300.0,
            8.0,
            [
                (Some(147.0), 147, 1_070.056_9, 1_510.597_1),
                (Some(135.0), 135, 1_826.573_7, 2_347.060_1),
                (Some(148.0), 148, 933.0245, 1_291.522_9),
            ],
        ),
        (
            150_000.0,
            4.0,
            [
                (None, 322, 1_129.457_6, 1_129.457_6),
                (Some(235.0), 235, 1_524.644_7, 1_561.942_7),
                (None, 273, 1_085.869_3, 1_085.869_3),
            ],
        ),
        (
            150_000.0,
            8.0,
            [
                (Some(172.0), 172, 1_636.115_0, 1_800.199_5),
                (Some(185.0), 185, 2_360.906_9, 2_647.695_0),
                (Some(198.0), 198, 1_520.018_9, 1_632.170_3),
            ],
        ),
    ];
    for (wash_usd, fuel_usd_gj, expected) in rows {
        let money = money(wash_usd, fuel_usd_gj);
        for (name, (day, best, least, end)) in CAMPAIGNS.into_iter().zip(expected) {
            let (readings, last) = campaign(name).unwrap();
            let told = judge(&readings, &money).unwrap();
            let found = (said(&told), hindsight(&told, &money, last));
            assert_eq!(found, (day, best), "{name} {money:?}");
            let cost = |day: u32| average_on(&told, &money, f64::from(day));
            assert!(near(cost(best), least, 1e-6), "{name}: {}", cost(best));
            assert!(near(cost(last), end, 1e-6), "{name}: {}", cost(last));
        }
    }
    let (readings, _) = campaign("E05-P1").unwrap();
    let told = judge(&readings, &Money::default()).unwrap();
    let one = told.iter().find(|t| t.day == 172.0).unwrap();
    for (got, want) in [
        (one.duty_w, 7.502_453e6),
        (one.clean_w, 9.579_605e6),
        (one.right_for_usd, 79_688.45),
    ] {
        assert!(near(got, want, 2e-7), "{got} {want}");
    }
    // The records ran on for 150 days after day 172: 327 days at 133.0970 dollars more a day.
    let late = |day: f64| put_off_usd(&told, &Money::default(), day);
    assert!(near(late(322.0), 43_522.72, 1e-5), "{}", late(322.0));
    assert_eq!((late(100.0), late(172.0)), (0.0, 0.0));
}

/// Over all the prices tried here the rule that forecasts nothing is at most one in a hundred dearer than the day that hindsight picks.
#[test]
fn the_rule_is_never_far_from_the_best_day() {
    let (mut spoke, mut silent) = (0, 0);
    for name in CAMPAIGNS {
        let (readings, last) = campaign(name).unwrap();
        for wash_usd in [20e3, 40e3, 55.3e3, 80e3, 120e3, 200e3, 300e3] {
            for fuel_usd_gj in [1.0, 2.0, 4.0, 6.0, 9.0, 12.0] {
                let money = money(wash_usd, fuel_usd_gj);
                let told = judge(&readings, &money).unwrap();
                let cost = |day: f64| average_on(&told, &money, day);
                let best = cost(f64::from(hindsight(&told, &money, last)));
                let day = said(&told);
                let cost = cost(day.unwrap_or(f64::from(last)));
                assert!(cost <= 1.01 * best, "{name} {money:?}: {cost} {best}");
                if day.is_some() {
                    spoke += 1;
                } else {
                    silent += 1;
                }
            }
        }
    }
    assert!(spoke > 60 && silent > 20, "{spoke} {silent}");
}

/// An exchanger whose deposit is known, read once a day by perfect thermometers, and the heat that it truly lost, W.
fn made(days: u32, deposit_m2_k_w: impl Fn(f64) -> f64) -> (Vec<Reading>, Vec<f64>) {
    let exchanger = PreheatExchanger {
        area_m2: 600.0,
        clean_w_m2_k: 436.0,
        tubes_per_pass: 220.0,
        inner_m: 0.019_86,
        outer_m: 0.025_4,
        density_kg_m3: 780.0,
        viscosity_m2_s: 0.7e-6,
    };
    let flow = |kelvin, kg_s, gravity| OilFlow {
        kelvin,
        kg_s,
        gravity,
    };
    let readings = (0..=days).map(f64::from).map(|day| {
        // The inlets swing, so that a cold week is not taken for dirt.
        let swing = 4.0 * (day / 9.0).sin();
        let hot = flow(600.0 + swing, 38.0, 0.944);
        let cold = flow(475.0 - swing, 105.0, 0.85);
        let run = exchanger.exchange(hot, cold, deposit_m2_k_w(day)).unwrap();
        let clean = exchanger.exchange(hot, cold, deposit_m2_k_w(0.0)).unwrap();
        let reading = Reading {
            day,
            hot,
            hot_out_k: run.residue_out_k,
            cold,
            cold_out_k: run.crude_out_k,
        };
        (reading, clean.duty_w - run.duty_w)
    });
    readings.unzip()
}

#[test]
fn a_known_deposit_is_found_again_and_the_rule_stops_on_the_best_day() {
    let (readings, lost_w) = made(500, |day| 6e-4 + 1.2e-5 * day);
    let money = Money::default();
    let told = judge(&readings, &money).unwrap();
    // Four dollars a gigajoule, from a furnace that gives 85 in 100.
    let usd = 4.0 / 0.85 * 86_400.0 / 1e9;
    for (t, lost_w) in told.iter().zip(&lost_w) {
        let apart = (t.loss_usd_day - lost_w * usd).abs();
        assert!(apart < 1e-3, "{t:?} {lost_w}");
    }
    let best = hindsight(&told, &money, 500);
    let day = said(&told).unwrap();
    assert!((day - f64::from(best)).abs() <= 1.0, "{day} {best}");
    assert!((50.0..400.0).contains(&day), "{day}");
    // A dearer wash waits longer, dearer fuel less long.
    let other = |money: Money| said(&judge(&readings, &money).unwrap()).unwrap();
    assert!(other(self::money(110_600.0, 4.0)) > day);
    assert!(other(self::money(55_300.0, 8.0)) < day);
    // Nothing grows on it: nothing to wash, for ever.
    let (still, _) = made(500, |_| 6e-4);
    assert_eq!(said(&judge(&still, &money).unwrap()), None);
}

#[test]
fn what_was_said_of_a_day_hangs_on_nothing_that_came_later() {
    let (readings, _) = campaign("E05-P3").unwrap();
    let all = judge(&readings, &Money::default()).unwrap();
    for n in 2..readings.len() {
        let some = judge(&readings[..n], &Money::default()).unwrap();
        assert_eq!(format!("{some:?}"), format!("{:?}", &all[..n]));
    }
}

#[test]
fn a_day_is_right_for_the_wash_that_it_names() {
    let (readings, _) = campaign("E02-P2").unwrap();
    let told = judge(&readings, &Money::default()).unwrap();
    let positive = told
        .iter()
        .enumerate()
        .filter(|(_, t)| t.right_for_usd > 0.0);
    let mut seen = 0;
    for (n, t) in positive {
        let there = |usd| judge(&readings, &money(usd, 4.0)).unwrap()[n];
        let same = there(t.right_for_usd);
        assert!(near(same.loss_usd_day, same.average_usd_day, 1e-9));
        assert!(there(0.99 * t.right_for_usd).wash && !there(1.01 * t.right_for_usd).wash);
        seen += 1;
    }
    assert!(seen >= 5, "{seen}");
}

#[test]
fn a_file_says_the_same_as_the_campaign_it_was_written_from() {
    let head = "day\thot_in_c\thot_out_c\tcold_in_c\tcold_out_c\thot_kg_s\tcold_kg_s\thot_gravity\tcold_gravity";
    let (readings, _) = campaign("E05-P1").unwrap();
    let c = |kelvin: f64| kelvin - 273.15;
    let row = |r: &Reading| {
        let cells = [
            r.day,
            c(r.hot.kelvin),
            c(r.hot_out_k),
            c(r.cold.kelvin),
            c(r.cold_out_k),
            r.hot.kg_s,
            r.cold.kg_s,
            r.hot.gravity,
            r.cold.gravity,
        ];
        cells.map(|cell| cell.to_string()).join("\t")
    };
    let rows: Vec<_> = readings.iter().map(row).collect();
    let text = format!("{head}\n{}\n", rows.join("\n"));
    let one = judge(&read(&text).unwrap(), &Money::default()).unwrap();
    let two = judge(&readings, &Money::default()).unwrap();
    assert_eq!(one.len(), two.len());
    for (a, b) in one.iter().zip(&two) {
        assert_eq!((a.day, a.wash), (b.day, b.wash));
        assert!(near(a.right_for_usd, b.right_for_usd, 1e-9));
    }
    let refused = |text: &str| matches!(read(text), Err(Unread::Table(_)));
    assert!(refused("day\thot_in_c\n"));
    assert!(refused(&format!("{head}\n1\t2\t3\n")));
    assert!(refused(&format!("{head}\nzero{}\n", "\t1".repeat(8))));
}

#[test]
fn a_reading_that_cannot_be_is_refused_by_its_day() {
    let (readings, _) = campaign("E05-P1").unwrap();
    let with = |change: &dyn Fn(&mut Reading)| {
        let mut spoiled = readings.clone();
        change(&mut spoiled[4]);
        judge(&spoiled, &Money::default()).unwrap_err()
    };
    let day = readings[4].day;
    // The hot side leaves colder than the cold side came in.
    let crossed = with(&|r| r.hot_out_k = r.cold.kelvin - 1.0);
    assert_eq!(crossed, Unread::Crossed(day));
    assert_eq!(with(&|r| r.cold_out_k = f64::NAN), Unread::Crossed(day));
    // A meter that reads half: one side gives about twice what the other takes.
    let half = with(&|r| r.cold.kg_s *= 0.5);
    assert!(
        matches!(half, Unread::Sides(at, apart) if at == day && apart > 0.5),
        "{half:?}"
    );
    let none = with(&|r| r.hot.kg_s = f64::NAN);
    assert!(
        matches!(none, Unread::Sides(at, _) if at == day),
        "{none:?}"
    );
    assert_eq!(with(&|r| r.day = 0.0), Unread::Order(0.0));
    let twice = readings[3].day;
    assert_eq!(with(&|r| r.day = twice), Unread::Order(twice));
    assert!(matches!(with(&|r| r.day = f64::NAN), Unread::Order(_)));
    // Lighter than any oil whose heat was measured.
    let light = with(&|r| r.cold.gravity = 0.70);
    assert!(
        matches!(light, Unread::Exchanger(at, _) if at == day),
        "{light:?}"
    );
    let one = judge(&readings[..1], &Money::default());
    assert!(matches!(one, Err(Unread::Table(_))));
    for (wash_usd, days_out) in [(-1.0, 5.0), (f64::NAN, 5.0), (0.0, 0.0)] {
        let money = Money {
            wash_usd,
            days_out,
            ..Money::default()
        };
        assert_eq!(judge(&readings, &money).unwrap_err(), Unread::Money);
    }
}
