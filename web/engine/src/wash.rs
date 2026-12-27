//! When does washing a heat exchanger pay? Runs `wash_day` on the thermometers of a real refinery's exchanger, for the visitor's prices.

use crate::json::{Json, Out};
use crate::{Reply, need_i64, wash_day};
use wash_day::{Money, average_on, campaign, hindsight, judge};

pub fn wash(req: &Json, out: &mut Out) -> Reply {
    let name = req.str("campaign").unwrap_or("");
    let (readings, last) =
        campaign(name).ok_or_else(|| format!("no campaign is called `{name}`"))?;
    let money = Money {
        wash_usd: need_i64(req, "wash_usd")?.clamp(1_000, 10_000_000) as f64,
        fuel_usd_gj: need_i64(req, "fuel_cents_gj")?.clamp(1, 100_000) as f64 / 100.0,
        ..Money::default()
    };
    let told = judge(&readings, &money).map_err(|error| format!("{error:?}"))?;
    let whole = |x: f64| x.round() as i64;
    out.arr_at("days");
    for (t, r) in told.iter().zip(&readings) {
        out.obj()
            .n("day", whole(t.day))
            .n("kw", whole(t.duty_w / 1e3))
            .n("clean_kw", whole(t.clean_w / 1e3))
            .n("crude_out_tenths_c", whole((r.cold_out_k - 273.15) * 10.0))
            .n("loss_usd", whole(t.loss_usd_day))
            .n("average_usd", whole(t.average_usd_day))
            .end_obj();
    }
    out.end_arr();
    // What the campaign costs a day if it ends on each of its days, from the first on.
    out.arr_at("ends");
    for day in 1..=last {
        out.item_n(whole(average_on(&told, &money, f64::from(day))));
    }
    out.end_arr();
    out.opt_n(
        "wash_on",
        told.iter().find(|t| t.wash).map(|t| whole(t.day)),
    )
    .n("best", i64::from(hindsight(&told, &money, last)))
    .n("last", i64::from(last))
    .n("days_out", whole(money.days_out));
    Ok(())
}
