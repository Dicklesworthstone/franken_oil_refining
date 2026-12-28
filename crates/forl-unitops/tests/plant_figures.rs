//! Every plant figure names a unit, a kind, a page and a source whose bytes are recorded. Whether the digits are the
//! source's own is checked by `scripts/plant/check_figures.py`, which reads the documents.
mod plant;

use std::collections::BTreeSet;

const KINDS: [&str; 12] = [
    "measured",
    "design",
    "correlation",
    "predicted by the authors",
    "derived by the authors",
    "simulated by the authors",
    "fitted by the authors",
    "entered by the authors in a simulator",
    "default of the authors' simulator",
    "measured, read off a chart",
    "operating range",
    "called industrial by the authors",
];

#[test]
fn every_figure_has_a_unit_a_kind_a_page_and_a_recorded_source() {
    let sources = plant::sources();
    let ids: BTreeSet<_> = sources.iter().map(|s| s[0]).collect();
    assert_eq!(ids.len(), sources.len(), "a source id is used twice");
    for [id, title, identifier, address, licence, bytes, sha256] in &sources {
        assert!(
            !title.is_empty() && !identifier.is_empty() && !licence.is_empty(),
            "{id}"
        );
        // An archive that prints the time of the download into the document never serves the same bytes twice.
        let fixed = [bytes, sha256] != [&"varies", &"varies"];
        // One site serves its papers without encryption only. Their digest shows whether they arrived unchanged.
        assert!(
            address.starts_with("https://") || fixed && address.starts_with("http://"),
            "{id}: {address}"
        );
        if fixed {
            assert!(bytes.parse::<u64>().is_ok_and(|n| n > 0), "{id}: {bytes}");
            assert!(
                sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit()),
                "{id}: {sha256}"
            );
        }
    }

    let figures = plant::figures();
    let mut seen = BTreeSet::new();
    let mut used = BTreeSet::new();
    for f in &figures {
        assert!(f.value().is_finite(), "{f:?}");
        assert!(!f.unit.is_empty(), "{f:?}");
        assert!(KINDS.contains(&f.kind), "{f:?}");
        assert!(ids.contains(f.source), "{f:?}");
        // "image 316": the number stands in a picture on that page.
        let page = f.page.strip_prefix("image ").unwrap_or(f.page);
        assert!(
            f.page == "-" || page.parse::<u32>().is_ok_and(|p| p > 0),
            "{f:?}"
        );
        assert!(seen.insert((f.case, f.quantity)), "twice: {f:?}");
        used.insert(f.source);
    }
    for point in plant::solubility() {
        let [role, .., source, page] = point;
        assert!(["fit", "check"].contains(&role), "{point:?}");
        assert!(page == "-" || page.parse::<u32>().is_ok(), "{point:?}");
        used.insert(source);
    }
    let sour_water = plant::sour_water();
    assert!(sour_water.iter().all(|row| row.number("page").is_some()));
    used.insert("wilson-1980");
    // The six fills of a coke drum, read off one slide.
    let walls = include_str!("../../../tests/fixtures/plant/coke_drum_wall.tsv");
    let mut fills = BTreeSet::new();
    for line in walls.lines().skip(1) {
        let cells: Vec<f64> = line.split('\t').map(|c| c.parse().unwrap()).collect();
        assert_eq!(cells.len(), 3, "{line}");
        fills.insert(cells[0] as u32);
    }
    assert_eq!(fills, BTreeSet::from([1, 2, 3, 4, 5, 6]));
    used.insert("orino-bedoya-2016");
    // The cuts of 37 crudes, which `plant_crude_cuts` reads.
    let crudes = include_str!("../../../tests/fixtures/plant/crude_cuts.tsv");
    for line in crudes.lines().skip(1).filter(|l| !l.starts_with("0\t")) {
        let page: u32 = line.split('\t').nth(3).unwrap().parse().unwrap();
        assert!((8..=13).contains(&page), "{line}");
    }
    used.insert("stratiev-2022");
    // The 35 dated runs of a cracker, which `plant_cracker_runs` reads.
    let runs = include_str!("../../../tests/fixtures/plant/cracker_runs.tsv");
    let widths: BTreeSet<_> = runs.lines().map(|l| l.split('\t').count()).collect();
    assert_eq!((runs.lines().count(), widths.len()), (36, 1));
    used.insert("stratiev-2023-runs");
    // The runs of a hydrocracker, which `plant_hydrocracker_runs` reads: 45 rows of one paper and 40 of the other.
    let runs = include_str!("../../../tests/fixtures/plant/hydrocracker_runs.tsv");
    let papers = ["A", "B"].map(|p| runs.lines().skip(1).filter(|l| l.starts_with(p)).count());
    assert_eq!(papers, [45, 40]);
    used.insert("georgiev-2023");
    // The blend of a refinery on 76 days, its crudes and its gas oil, which `plant_crude_blend` reads.
    let cuts = include_str!("../../../tests/fixtures/plant/crude_blend_cuts.tsv");
    let days = include_str!("../../../tests/fixtures/plant/crude_blend.tsv");
    let gas_oil = include_str!("../../../tests/fixtures/plant/gas_oil_sulfur.tsv");
    let lines = [cuts, days, gas_oil].map(|table| table.lines().count());
    assert_eq!(lines, [52, 77, 25]);
    used.insert("stratiev-2024-crudes");
    used.insert("stratiev-2024-crudes-supplement");
    // The constants of light hydrocarbons, which `hydrocarbons` in forl-thermo-bridge reads.
    let oils = include_str!("../../../tests/fixtures/plant/hydrocarbons.tsv");
    let widths: BTreeSet<_> = oils.lines().map(|l| l.split('\t').count()).collect();
    assert_eq!((oils.lines().count(), widths), (41, BTreeSet::from([40])));
    used.insert("chemicals-1.5.2");
    // Those of thirteen gases and olefins beside them, and how strongly two substances attract each other, which `gases` in forl-thermo-bridge reads.
    let gases = include_str!("../../../tests/fixtures/plant/gases.tsv");
    let pairs = include_str!("../../../tests/fixtures/plant/interactions.tsv");
    assert_eq!([gases, pairs].map(|table| table.lines().count()), [14, 121]);
    used.insert("thermo-0.6.1");
    // Hydrocarbons with a measured critical point, which hold the law for an oil's cuts.
    let points = include_str!("../../../tests/fixtures/plant/critical_points.tsv");
    assert_eq!(points.lines().count(), 52);
    // The carbon numbers of 43 solvents, which `carbon_numbers` in forl-flowsheet reads. Each class adds up to its total.
    let solvents = include_str!("../../../tests/fixtures/plant/solvents.tsv");
    let mut names = BTreeSet::new();
    for line in solvents.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells.len(), 14, "{line}");
        let number = |cell: &&str| cell.parse::<f64>().ok();
        let carbons: f64 = cells[6..].iter().filter_map(number).sum();
        assert!(
            (carbons - number(&cells[5]).unwrap()).abs() < 0.5,
            "{line}: {carbons}"
        );
        names.insert(cells[0]);
    }
    assert_eq!(names.len(), 43);
    used.insert("carb-98-310");
    // The hours of twenty-three stack tests at an airport, which `plant_hydrogen_stack` and `plant_detroit_five` read.
    let weather = include_str!("../../../tests/fixtures/plant/detroit_weather.tsv");
    let mut tests = BTreeSet::new();
    for line in weather.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        let [case, utc, dew, pressure, source] = cells[..] else {
            panic!("{line}");
        };
        assert!(utc.len() == 19 && source.ends_with(&utc[..4]), "{line}");
        assert!([dew, pressure].iter().all(|n| n.parse::<i32>().is_ok()));
        tests.insert(case);
        used.insert(source);
    }
    assert_eq!(tests.len(), 23);
    // What monoethanolamine gives off with carbon dioxide and how fast it takes it up, which `amine_moves_reference.py` and `plant_amine_moves` read.
    let heats = include_str!("../../../tests/fixtures/plant/mea_heat.tsv");
    let uptake = include_str!("../../../tests/fixtures/plant/mea_uptake.tsv");
    assert_eq!(
        [heats, uptake].map(|table| table.lines().count()),
        [111, 51]
    );
    for (table, width, source) in [(heats, 7, 6), (uptake, 8, 6)] {
        for line in table.lines().skip(1) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), width, "{line}");
            assert!(
                cells[1..source]
                    .iter()
                    .all(|n| *n == "-" || n.parse::<f64>().is_ok())
            );
            used.insert(cells[source]);
        }
    }
    // The hours of one day at the same airport, in whose air the refinery's cooling tower stands.
    let weather = include_str!("../../../tests/fixtures/plant/refinery_weather.tsv");
    let mut hours = 0;
    for (hour, line) in weather.lines().skip(1).enumerate() {
        let cells: Vec<_> = line.split('\t').collect();
        let [utc, air, dew, pressure, source] = cells[..] else {
            panic!("{line}");
        };
        assert_eq!(utc, format!("2019-02-04T{hour:02}:53:00"));
        let [air, dew, pressure] = [air, dew, pressure].map(|n| n.parse::<i32>().expect(line));
        assert!(dew <= air && (9_000..11_000).contains(&pressure), "{line}");
        used.insert(source);
        hours += 1;
    }
    assert_eq!(hours, 24);
    // What the fans of a pilot plant took in 24 states, and everything in that plant together, which `cooling` in forl-flowsheet reads.
    let power = include_str!("../../../tests/fixtures/plant/cooling_power_runs.tsv");
    for (i, line) in power.lines().skip(1).enumerate() {
        let cells: Vec<f64> = line.split('\t').map(|n| n.parse().expect(line)).collect();
        assert!(cells.len() == 3 && cells[0] == (i + 1) as f64 && cells[1] < cells[2]);
    }
    assert_eq!(power.lines().count(), 25);
    // It has the law of fans in words: their power goes with the cube of the speed.
    used.insert("doe-fan-sourcebook");
    // The points of a cooling tower, which `cooling_tower` in forl-flowsheet reads. Its first file repeats those of the third, and the second one of them.
    let points = include_str!("../../../tests/fixtures/plant/cooling_tower_runs.tsv");
    let points: Vec<Vec<_>> = points
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let numbers = |row: &[&'static str]| row[3..].to_vec();
    let by_name: std::collections::BTreeMap<_, _> = points
        .iter()
        .map(|row| (format!("{}:{}", row[0], row[1]), numbers(row)))
        .collect();
    assert_eq!((points.len(), by_name.len()), (165, 165));
    let doubled: Vec<_> = points.iter().filter(|row| row[2] != "-").collect();
    assert_eq!(doubled.len(), 18);
    assert!(doubled.iter().all(|row| by_name[row[2]] == numbers(row)));
    // A later campaign of the same tower, from another record: 24 rows, and one of them twice.
    let later = include_str!("../../../tests/fixtures/plant/cooling_tower_later.tsv");
    let later: Vec<Vec<_>> = later
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let numbered = |(i, row): (usize, &Vec<&str>)| row.len() == 14 && row[1] == (i + 1).to_string();
    assert!(later.len() == 24 && later.iter().enumerate().all(numbered));
    assert_eq!(later[6][2..], later[14][2..]);
    used.insert("almeria-coolers-2025");
    // The points of the condenser of the same plant, which `condenser` in forl-flowsheet reads: three campaigns, and the same row twice in the last.
    let condenser = include_str!("../../../tests/fixtures/plant/condenser_runs.tsv");
    let condenser: Vec<Vec<_>> = condenser
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let campaigns = ["SC-cal", "SC-val", "CC-val"].map(|name| {
        let own: Vec<_> = condenser.iter().filter(|row| row[0] == name).collect();
        let numbered =
            |(i, row): (usize, &&Vec<&str>)| row.len() == 8 && row[1] == (i + 1).to_string();
        assert!(own.iter().enumerate().all(numbered), "{name}");
        own.len()
    });
    assert_eq!(campaigns, [16, 15, 24]);
    assert_eq!(condenser[31 + 6][2..], condenser[31 + 14][2..]);
    used.insert("almeria-condenser-calibration");
    used.insert("almeria-condenser-validation");
    // The points of its air cooler, which `air_cooler` in forl-flowsheet reads. At six of the last campaign the fan stands still.
    let cooler = include_str!("../../../tests/fixtures/plant/air_cooler_runs.tsv");
    let cooler: Vec<Vec<_>> = cooler
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let campaigns = ["DC-cal", "DC-val", "CC-val"].map(|name| {
        let own: Vec<_> = cooler.iter().filter(|row| row[0] == name).collect();
        let numbered =
            |(i, row): (usize, &&Vec<&str>)| row.len() == 7 && row[1] == (i + 1).to_string();
        assert!(own.iter().enumerate().all(numbered), "{name}");
        let runs = own.iter().filter(|row| row[4] != "0" && row[4] != "0.0");
        (own.len(), runs.count())
    });
    assert_eq!(campaigns, [(27, 27), (27, 27), (24, 18)]);
    used.insert("almeria-cooler-calibration");
    used.insert("almeria-cooler-validation");
    // Every tenth hour of a gas turbine, which `gas_turbine` in forl-flowsheet reads.
    let turbine = include_str!("../../../tests/fixtures/plant/gas_turbine_hours.tsv");
    let turbine: Vec<Vec<_>> = turbine
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let years = ["2011", "2012", "2013", "2014", "2015"].map(|year| {
        let own: Vec<_> = turbine.iter().filter(|row| row[0] == year).collect();
        let tenth =
            |(i, row): (usize, &&Vec<&str>)| row.len() == 11 && row[1] == (10 * i + 1).to_string();
        assert!(own.iter().enumerate().all(tenth), "{year}");
        own.len()
    });
    assert_eq!(years, [742, 763, 716, 716, 739]);
    used.insert("uci-gas-turbine-2019");
    // Propane machines, which `cold` in forl-flowsheet reads: two that were measured, a maker's list, and the points on which their law was set.
    for (table, rows, source) in [
        (
            include_str!("../../../tests/fixtures/plant/cold_aachen_forecast.tsv"),
            195,
            "klebig-2026",
        ),
        (
            include_str!("../../../tests/fixtures/plant/cold_barcelona_forecast.tsv"),
            29,
            "bellanco-2021",
        ),
        (
            include_str!("../../../tests/fixtures/plant/cold_makers_forecast.tsv"),
            906,
            "widmaier-2025",
        ),
        (
            include_str!("../../../tests/fixtures/plant/cold_set_on_reference.tsv"),
            60,
            "widmaier-2025",
        ),
    ] {
        let mut lines = table.lines().filter(|line| !line.starts_with("# "));
        let columns = lines.next().unwrap().split('\t').count();
        let each: Vec<_> = lines.map(|line| line.split('\t').count()).collect();
        assert_eq!(each, vec![columns; rows], "{source}");
        used.insert(source);
    }
    // The other way round, a figure or a solubility point without a recorded source fails here as well.
    assert_eq!(used, ids, "a source without figures");
}

/// The survey was read by eye from a scan. What a stripper removes must follow from what goes in and out, and its steam per
/// gallon from its steam and its water. Six removals do not, and the scan shows those digits clearly, so the slips are the
/// print's. That of stripper 7 follows from the smallest value out, and that of 48/1 from the largest value in.
#[test]
fn the_survey_of_strippers_follows_from_itself_except_where_the_print_slips() {
    let strippers = plant::strippers();
    let names: BTreeSet<_> = strippers.iter().map(|s| s.text("stripper")).collect();
    assert_eq!((names.len(), strippers.len()), (60, 60));

    let (mut removals, mut slips) = (0, Vec::new());
    for s in &strippers {
        for gas in ["nh3", "h2s"] {
            let cell = |part: &str| s.number(&format!("{gas}_{part}"));
            if let (Some(before), Some(after), Some(printed)) =
                (cell("in"), cell("out"), cell("removed"))
            {
                removals += 1;
                if (100.0 * (1.0 - after / before) - printed).abs() > 0.5 {
                    slips.push(format!("{} {gas}", s.text("stripper")));
                }
            }
        }
    }
    slips.sort();
    let known = [
        "20B nh3",
        "38A nh3",
        "41 nh3",
        "48/1 nh3",
        "54B/2 h2s",
        "7 nh3",
    ];
    assert_eq!((removals, slips), (110, known.map(String::from).to_vec()));

    // Two digits of steam per gallon leave a fifth at the smallest. Stripper 44 counts its recycled water.
    let mut steams = 0;
    for s in &strippers {
        let cells = ["steam_mlb_h", "feed_gpm", "steam_lb_gal"].map(|c| s.number(c));
        if let [Some(steam), Some(feed), Some(printed)] = cells {
            let miss = steam * 1000.0 / (feed * 60.0) / printed - 1.0;
            assert!(
                miss.abs() < 0.2 || s.text("stripper") == "44",
                "{s:?}: {miss}"
            );
            steams += 1;
        }
    }
    assert_eq!(steams, 52);

    // Steam that only heats the feed and steam that strips make up the whole.
    let mut parts = 0;
    for s in &strippers {
        let cells = ["heating_mlb_h", "stripping_mlb_h", "steam_mlb_h"].map(|c| s.number(c));
        if let [Some(heating), Some(stripping), Some(steam)] = cells {
            assert!((heating + stripping - steam).abs() < 0.051, "{s:?}");
            parts += 1;
        }
    }
    println!("{parts} towers print both parts of their steam");
}

/// EPA prints the error of each prediction beside the measured losses of eleven floating roofs. The mean of the table here is
/// the one it prints.
#[test]
fn the_measured_tank_losses_give_the_error_that_the_epa_prints() {
    let tanks = plant::tanks();
    let count = |roof: &str| tanks.iter().filter(|t| t.text("roof") == roof).count();
    let roofs = ["fixed", "external floating", "internal floating"];
    assert_eq!((roofs.map(count), tanks.len()), ([30, 11, 1], 42));
    for t in &tanks {
        assert!(t.number("measured_lb_d").is_some_and(|m| m > 0.0), "{t:?}");
        assert!(t.number("vapor_pressure_psi").is_some_and(|p| p > 0.0));
        assert!(t.text("roof") == "fixed" || t.number("diameter_ft").is_some());
    }
    let errors: Vec<f64> = tanks
        .iter()
        .filter(|t| t.text("roof") == "external floating")
        .map(|t| t.number("predicted_lb_d").unwrap() / t.number("measured_lb_d").unwrap() - 1.0)
        .collect();
    let mean = errors.iter().sum::<f64>() / errors.len() as f64;
    let printed = plant::plant("tank-losses/external-floating", "mean_relative_error");
    assert!((mean - printed).abs() < 0.005, "{mean} {printed}");
}

/// A plant's own figures must fit together before a model is compared with them.
#[test]
fn the_new_plants_agree_with_themselves() {
    // Sulfur in the two sour gases against liquid sulfur. Standard atomic masses.
    let (h, n, o, c, s) = (1.008, 14.007, 15.999, 12.011, 32.06);
    let sulfur = |gas: &str, parts: &[(&str, f64)]| {
        let figure = |what: &str| plant::plant("sulfur-plant/industrial", what);
        let mass: f64 = parts
            .iter()
            .map(|(name, molar)| figure(&format!("{gas}_{name}")) * molar)
            .sum();
        figure(gas) / mass * figure(&format!("{gas}_h2s")) * s
    };
    let (h2, h2o, h2s) = (2.0 * h, 2.0 * h + o, 2.0 * h + s);
    let acid = [("h2", h2), ("h2o", h2o), ("h2s", h2s), ("ch4", c + 4.0 * h)];
    let fed = sulfur("acid_gas", &acid)
        + sulfur(
            "stripper_gas",
            &[("h2o", h2o), ("h2s", h2s), ("nh3", n + 3.0 * h)],
        );
    let recovered = plant::plant("sulfur-plant/industrial", "sulfur") / fed;
    assert!((0.995..1.0).contains(&recovered), "{recovered}");

    // The vacuum column: the heat that condenses the light gas oil, the wash oil that never arrived, and the oil's density.
    let vacuum = |what: &str| plant::plant("vacuum-column/glitsch-3", what);
    let condensing = vacuum("light_gas_oil") * vacuum("light_gas_oil_condensing_heat") / 1e6;
    let printed = vacuum("light_pumparound_from_condensing");
    assert!((condensing / printed - 1.0).abs() < 0.003, "{condensing}");
    let missing = vacuum("wash_oil_from_heat_balance") - vacuum("wash_oil");
    assert_eq!(missing, vacuum("wash_oil_missing"));
    let products = vacuum("light_gas_oil") + vacuum("heavy_gas_oil") + vacuum("residue");
    // Pounds per hour over barrels of 42 US gallons a day, against water at 8.337 lb per gallon.
    let gravity = products * 24.0 / (vacuum("feed") * 42.0) / 8.337;
    assert!((0.94..0.98).contains(&gravity), "{gravity}");

    // The modern stripper: both gases leave nearly whole, and its steam lies in the range that the same paper calls typical.
    let stripper = |what: &str| plant::plant("sour-water-stripper/al-dhafiri", what);
    for gas in ["nh3", "h2s"] {
        let left = stripper(&format!("{gas}_out")) / stripper(&format!("{gas}_in"));
        assert!(left < 0.01, "{gas} {left}");
    }
    assert!((60.0..300.0).contains(&(stripper("steam") / stripper("feed"))));

    // The crude column: what the chart gives for six products, with the simulated light ends, is the crude.
    let crude = |what: &str| plant::plant("crude-column/radu", what);
    let names = [
        "naphtha",
        "kerosene",
        "light_diesel",
        "diesel",
        "gas_oil",
        "residue",
    ];
    let drawn: f64 = names.iter().map(|n| crude(&format!("{n}_flow"))).sum();
    let light = plant::plant("crude-column/radu-simulated", "light_ends_flow");
    let share = (drawn + light) / (crude("crude") / 24.0);
    assert!((0.98..1.0).contains(&share), "{share}");
    // The tower gets hotter from the top to the flash zone.
    let trays = [1, 2, 4, 12, 14, 20, 25, 42].map(|t| crude(&format!("tray_{t}_temperature")));
    assert!(trays.is_sorted(), "{trays:?}");
}

#[test]
fn a_printed_number_is_read_as_its_page_means_it() {
    for (printed, value) in [
        ("4,160.5", 4_160.5),
        ("8,786", 8_786.0),
        ("0,46", 0.46),
        ("23,61", 23.61),
        ("4.498,3", 4_498.3),
        ("1.0123", 1.0123),
        ("1.012.3", 1_012.3),
        ("2 900", 2_900.0),
        ("<5", 5.0),
        ("−2.9", -2.9),
    ] {
        let figure = plant::Figure {
            case: "case",
            quantity: "quantity",
            printed,
            unit: "1",
            kind: "measured",
            source: "source",
            page: "1",
        };
        assert_eq!(figure.value(), value, "{printed}");
    }
}
