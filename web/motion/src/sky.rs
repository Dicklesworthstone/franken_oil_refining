//! The sky over the plant at one hour of the year: where the sun stands, what the air and the clouds make of its light,
//! and how bright that leaves the ground.
//!
//! Sunlight is a black body's, `fs-render`'s Planck law scaled to the solar constant. Air scatters it by `fs-material`'s
//! Rayleigh cross-section, haze by Henyey and Greenstein's phase function, and ozone takes its share of the orange,
//! which is what makes dusk blue. The light is followed through a round Earth's atmosphere at eight wavelengths:
//! scattered once along each line of sight, and again and again on the way there, order by order. Clouds are the
//! station's own report, weighed as Kasten and Czeplak measured them.

use fs_material::gas_scattering::MolecularRayleigh;
use fs_math::det;
use fs_render::spectral::{cie_x, cie_y, cie_z, xyz_to_linear_srgb};
use fs_render::volumes::{hg_pdf_cos, planck};
use std::sync::OnceLock;

use crate::given;
use crate::weather::ZERO_C;

const PI: f64 = core::f64::consts::PI;
const EARTH: f64 = 6.371e6;
const TOP: f64 = 8.0e4;
/// Middles of eight bands of visible light, 40 nm wide [nm].
const BANDS: usize = 8;
const WIDE: f64 = 40.0;
type Light = [f64; BANDS];
const fn band(i: usize) -> f64 {
    400.0 + WIDE * (i as f64 + 0.5)
}
/// Steps of the sky's picture: round from the sun to the point opposite, and up from the horizon.
pub const ROUND: usize = 49;
pub const UP: usize = 25;
/// Numbers before the picture in what `sky` returns.
pub const HEAD: usize = 20;

/// Where the sun stands: elevation and compass bearing [rad], and its distance [AU]. The low-precision formulas of the
/// Astronomical Almanac, good to a hundredth of a degree.
#[must_use]
pub fn sun(unix: f64, latitude: f64, longitude: f64) -> (f64, f64, f64) {
    let rad = PI / 180.0;
    let n = unix / 86_400.0 + 2_440_587.5 - 2_451_545.0;
    let g = (357.528 + 0.985_600_3 * n) * rad;
    let lambda =
        (280.460 + 0.985_647_4 * n + 1.915 * det::sin(g) + 0.020 * det::sin(2.0 * g)) * rad;
    let tilt = (23.439 - 4.0e-7 * n) * rad;
    let right = det::atan2(det::cos(tilt) * det::sin(lambda), det::cos(lambda));
    let up = det::asin(det::sin(tilt) * det::sin(lambda));
    // Sidereal time turns the sky over the station.
    let turned = (280.460_618_37 + 360.985_647_366_29 * n + longitude) * rad - right;
    let lat = latitude * rad;
    let height =
        det::asin(det::sin(lat) * det::sin(up) + det::cos(lat) * det::cos(up) * det::cos(turned));
    let bearing = det::atan2(
        -det::sin(turned) * det::cos(up),
        det::sin(up) * det::cos(lat) - det::cos(up) * det::sin(lat) * det::cos(turned),
    );
    (
        height,
        bearing.rem_euclid(2.0 * PI),
        1.000_14 - 0.016_71 * det::cos(g) - 0.000_14 * det::cos(2.0 * g),
    )
}

/// The air of one hour as light meets it.
struct Column {
    /// Sunlight above the air [W/m2/nm].
    sun: Light,
    /// Scattering by air at the ground, what haze takes there, and what ozone takes in the middle of its layer [1/m].
    air: Light,
    haze: Light,
    ozone: Light,
    /// Height in which the air thins out by e [m].
    fall: f64,
}
impl Column {
    fn new(distance: f64, celsius: f64, hpa: f64, [depth, exponent]: [f64; 2]) -> Self {
        const BOLTZMANN: f64 = 1.380_649e-23;
        let molecule = MolecularRayleigh::try_new(
            given::AIR_REFRACTS.value,
            given::ATM.value / (BOLTZMANN * 288.15),
            550.0,
            given::AIR_DEPOLARIZES.value,
            fs_material_source(),
        )
        .expect("air's refractivity is that of a dilute gas");
        let kelvin = celsius + ZERO_C;
        let crowd = 100.0 * hpa / (BOLTZMANN * kelvin);
        let kt = given::SUN_K.value / 1.438_776_877e7;
        let whole = det::powi(kt, 4) * det::powi(PI, 4) / 15.0;
        let air: Light = core::array::from_fn(|i| {
            molecule.cross_section_m2(band(i)).expect("visible light") * crowd
        });
        Self {
            sun: core::array::from_fn(|i| {
                given::SUN_W.value / (distance * distance) * planck(band(i), given::SUN_K.value)
                    / whole
            }),
            air,
            haze: core::array::from_fn(|i| {
                depth / given::HAZE_FALL.value * det::pow(band(i) / 500.0, -exponent)
            }),
            ozone: core::array::from_fn(|i| {
                given::OZONE.value * 2.687e20 / 15_000.0 * given::ozone(band(i))
            }),
            fall: BOLTZMANN * kelvin / (28.965e-3 / 6.022_140_76e23 * 9.806_65),
        }
    }
    /// How much there is of air, haze and ozone at a height, as a share of what `new` holds.
    fn at(&self, h: f64) -> [f64; 3] {
        [
            det::exp(-h / self.fall),
            det::exp(-h / given::HAZE_FALL.value),
            (1.0 - (h - 25_000.0).abs() / 15_000.0).max(0.0),
        ]
    }
    /// Air, haze and ozone on the way out from a height along a line, in metres of what `new` holds. None where the
    /// Earth is in the way.
    fn out(&self, h: f64, cos: f64) -> Option<[f64; 3]> {
        const N: usize = 9;
        let r = EARTH + h;
        let near = r * det::sqrt((1.0 - cos * cos).max(0.0));
        if cos < 0.0 && near < EARTH {
            return None;
        }
        let (turn, end) = (
            -r * cos,
            det::sqrt(((EARTH + TOP) * (EARTH + TOP) - near * near).max(0.0)),
        );
        let mut sum = [0.0; 3];
        // Outward from the lowest point of the line, in steps that lengthen as the air thins out.
        let mut run = |from: f64, to: f64| {
            for i in 0..N {
                let (a, b) = (i as f64 / N as f64, (i + 1) as f64 / N as f64);
                let (a, b) = (from + (to - from) * a * a, from + (to - from) * b * b);
                let mid = 0.5 * (a + b);
                let here = self.at(det::sqrt(near * near + mid * mid) - EARTH);
                for k in 0..3 {
                    sum[k] += here[k] * (b - a).abs();
                }
            }
        };
        if cos < 0.0 {
            run(0.0, turn);
            run(0.0, end);
        } else {
            run(-turn, end);
        }
        Some(sum)
    }
    fn dims(&self, i: usize, [air, haze, ozone]: [f64; 3]) -> f64 {
        det::exp(-(self.air[i] * air + self.haze[i] * haze + self.ozone[i] * ozone))
    }
    /// Sunlight that reaches a height [W/m2/nm], where the sun's height there has this sine.
    fn sunlight(&self, h: f64, sine: f64) -> Light {
        self.out(h, sine).map_or([0.0; BANDS], |way| {
            core::array::from_fn(|i| self.sun[i] * self.dims(i, way))
        })
    }
    /// Walks a line of sight. `work` gets each piece's height, its place, the share of light that comes back from it, and
    /// its length.
    fn walk(
        &self,
        from: f64,
        cos: f64,
        n: usize,
        mut work: impl FnMut(f64, f64, &Light, f64),
    ) -> (f64, Light) {
        let r = EARTH + from;
        let near2 = r * r * (1.0 - cos * cos);
        let ground = cos < 0.0 && near2 < EARTH * EARTH;
        let long = if ground {
            -r * cos - det::sqrt(EARTH * EARTH - near2)
        } else {
            -r * cos + det::sqrt((EARTH + TOP) * (EARTH + TOP) - near2)
        };
        let mut past = [0.0; 3];
        for i in 0..n {
            let (a, b) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
            let (a, b) = (long * a * a, long * b * b);
            let mid = 0.5 * (a + b);
            let h = det::sqrt(r * r + mid * mid + 2.0 * r * mid * cos) - EARTH;
            let here = self.at(h);
            let half: [f64; 3] = core::array::from_fn(|k| past[k] + 0.5 * here[k] * (b - a));
            work(h, mid, &core::array::from_fn(|i| self.dims(i, half)), b - a);
            for k in 0..3 {
                past[k] += here[k] * (b - a);
            }
        }
        (
            long,
            if ground {
                core::array::from_fn(|i| self.dims(i, past))
            } else {
                [0.0; BANDS]
            },
        )
    }
}
fn fs_material_source() -> fs_blake3::ContentHash {
    fs_blake3::hash_domain(
        "forl-web-motion.air-refractivity",
        given::AIR_REFRACTS.source.url.as_bytes(),
    )
}
/// The haze over the station at an hour of the year: its optical depth at 500 nm and its Angstrom exponent, from month to
/// month as NASA measured them.
#[must_use]
pub fn haze(unix: f64) -> [f64; 2] {
    let table: Vec<[f64; 2]> = include_str!("../../data/haze.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut v = l.split(' ').skip(1).map_while(|v| v.parse().ok());
            Some([v.next()?, v.next()?])
        })
        .collect();
    // Months of 1970 and after, from the middle of one to the middle of the next.
    let at = (unix / (86_400.0 * 365.242_5) * 12.0 - 0.5).rem_euclid(12.0);
    let (i, u) = (at as usize, at.fract());
    core::array::from_fn(|k| table[i % 12][k] * (1.0 - u) + table[(i + 1) % 12][k] * u)
}
/// How much green light a metre of air at the ground takes out of a line of sight [1/m]. When the station sees less than
/// the ten miles at which its report stops, that says it: Koschmieder. Otherwise it is the air's and the haze's.
fn dimming(column: &Column, sight: f64) -> f64 {
    let clear = column.air[4] + column.haze[4];
    if sight < 16_000.0 {
        (3.912 / sight.max(50.0)).max(clear)
    } else {
        clear
    }
}
/// Light that has been scattered more than once: how much of it passes through a place from each direction, on average,
/// over a grid of heights and of sun heights round the present one. Each order of scattering is gathered from the one
/// before it, along lines that run out of the air or into the ground, until what is left is a tail that shrinks evenly.
struct Glow {
    cells: Vec<Light>,
    first: f64,
}
const HIGH: usize = 9;
const SUNS: usize = 9;
const APART: f64 = 0.05;
const ORDERS: usize = 4;
/// Where on the grid a line gathers light, and what share of it arrives.
struct Piece {
    h: f64,
    sun: f64,
    share: Light,
}
impl Glow {
    fn new(column: &Column, sun: f64) -> Self {
        const COS: usize = 8;
        const ROUND: usize = 4;
        const STEPS: usize = 10;
        const LINES: usize = COS * ROUND;
        let first = sun - APART * (SUNS as f64 - 1.0) / 2.0;
        let mut air: Vec<Piece> = Vec::with_capacity(HIGH * SUNS * LINES * STEPS);
        let mut ground: Vec<Option<Piece>> = Vec::with_capacity(HIGH * SUNS * LINES);
        let mut order = Self {
            cells: Vec::with_capacity(HIGH * SUNS),
            first,
        };
        for j in 0..HIGH {
            let h = TOP * 0.75 * det::powi(j as f64 / (HIGH - 1) as f64, 2) + 2.0;
            for s in 0..SUNS {
                let up = first + APART * s as f64;
                let (sin, cos) = (det::sin(up), det::cos(up));
                let mut once = [0.0; BANDS];
                for line in 0..LINES {
                    let c = ((line / ROUND) as f64 + 0.5) / COS as f64 * 2.0 - 1.0;
                    let across = det::sqrt(1.0 - c * c)
                        * det::cos(((line % ROUND) as f64 + 0.5) / ROUND as f64 * PI);
                    // The sine of the sun's height, seen from a place further along.
                    let there = |t: f64, h2: f64| {
                        (((EARTH + h) * sin + t * (c * sin + across * cos)) / (EARTH + h2))
                            .clamp(-1.0, 1.0)
                    };
                    let (long, left) = column.walk(h, c, STEPS, |h2, t, dims, step| {
                        let light = column.sunlight(h2, there(t, h2));
                        let [thin, haze, _] = column.at(h2);
                        let share = core::array::from_fn(|i| {
                            dims[i]
                                * (column.air[i] * thin
                                    + given::HAZE_KEEPS.value * column.haze[i] * haze)
                                * step
                        });
                        for i in 0..BANDS {
                            once[i] += share[i] * light[i] / (4.0 * PI);
                        }
                        air.push(Piece {
                            h: h2,
                            sun: det::asin(there(t, h2)),
                            share,
                        });
                    });
                    ground.push((left[0] > 0.0).then(|| {
                        let sine = there(long, 0.0);
                        let light = column.sunlight(0.0, sine);
                        let share: Light = left.map(|v| v * given::GROUND_KEEPS.value / PI);
                        for i in 0..BANDS {
                            once[i] += share[i] * light[i] * sine.max(0.0);
                        }
                        Piece {
                            h: 0.0,
                            sun: det::asin(sine),
                            share,
                        }
                    }));
                }
                order.cells.push(once.map(|v| v / LINES as f64));
            }
        }
        let mut all = order.cells.clone();
        for n in 1..=ORDERS {
            // What this order sends down on level ground, for each height of the sun.
            let mut down = [[0.0; BANDS]; SUNS];
            let mut next = Vec::with_capacity(HIGH * SUNS);
            for cell in 0..HIGH * SUNS {
                let mut sum = [0.0; BANDS];
                for line in 0..LINES {
                    let mut seen = [0.0; BANDS];
                    for piece in &air[(cell * LINES + line) * STEPS..][..STEPS] {
                        let from = order.at(piece.h, piece.sun);
                        for i in 0..BANDS {
                            seen[i] += piece.share[i] * from[i];
                        }
                    }
                    let c = ((line / ROUND) as f64 + 0.5) / COS as f64 * 2.0 - 1.0;
                    for i in 0..BANDS {
                        if cell < SUNS && c > 0.0 {
                            down[cell][i] += 4.0 * PI * c * seen[i] / LINES as f64;
                        }
                        sum[i] += seen[i];
                    }
                }
                next.push(sum.map(|v| v / LINES as f64));
            }
            for (cell, sum) in next.iter_mut().enumerate() {
                for piece in ground[cell * LINES..][..LINES].iter().flatten() {
                    let s = (((piece.sun - first) / APART).round().max(0.0) as usize).min(SUNS - 1);
                    for i in 0..BANDS {
                        sum[i] += piece.share[i] * down[s][i] / LINES as f64;
                    }
                }
            }
            for (cell, new) in next.iter().enumerate() {
                for i in 0..BANDS {
                    let shrinks = if n == ORDERS {
                        (new[i] / order.cells[cell][i].max(1.0e-300)).min(0.9)
                    } else {
                        0.0
                    };
                    all[cell][i] += new[i] / (1.0 - shrinks);
                }
            }
            order.cells = next;
        }
        Self { cells: all, first }
    }
    fn at(&self, h: f64, sun: f64) -> Light {
        let j =
            (det::sqrt((h / (TOP * 0.75)).max(0.0)) * (HIGH - 1) as f64).min(HIGH as f64 - 1.001);
        let s = ((sun - self.first) / APART).clamp(0.0, SUNS as f64 - 1.001);
        let (j0, s0) = (j as usize, s as usize);
        let (u, v) = (j - j0 as f64, s - s0 as f64);
        let cell = |a: usize, b: usize, i: usize| self.cells[a * SUNS + b][i];
        core::array::from_fn(|i| {
            (cell(j0, s0, i) * (1.0 - v) + cell(j0, s0 + 1, i) * v) * (1.0 - u)
                + (cell(j0 + 1, s0, i) * (1.0 - v) + cell(j0 + 1, s0 + 1, i) * v) * u
        })
    }
}

/// Eight bands to linear sRGB, in candela for each square metre from a radiance, or in lux from an irradiance.
fn rgb(light: &Light) -> [f64; 3] {
    /// What the eye makes of each band. It is worked out once, and one band at a time: taken two at a time, these
    /// curves come out wrong in some builds of JavaScriptCore, the engine of Safari (seen in Bun 1.4.0).
    static EYE: OnceLock<[Light; 3]> = OnceLock::new();
    let eye = EYE.get_or_init(|| {
        let curves: [fn(f64) -> f64; 3] = [cie_x, cie_y, cie_z];
        curves.map(|curve| core::array::from_fn(|i| curve(core::hint::black_box(band(i)))))
    });
    xyz_to_linear_srgb(
        eye.map(|weigh| 683.0 * WIDE * (0..BANDS).map(|i| light[i] * weigh[i]).sum::<f64>()),
    )
}
#[must_use]
pub fn bright(c: [f64; 3]) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

pub struct Sky {
    /// The sun's elevation and bearing [rad].
    pub up: f64,
    pub bearing: f64,
    /// Lux on a face square to the sun, and on level ground from the clear sky, both without clouds.
    pub sun: [f64; 3],
    pub clear: [f64; 3],
    /// What a metre of air at the ground takes out of green light [1/m].
    pub dims: f64,
    /// Luminance of the clear sky [cd/m2], `ROUND` across and `UP` high.
    pub picture: Vec<[f64; 3]>,
}
impl Sky {
    #[must_use]
    pub fn new(unix: f64, celsius: f64, hpa: f64, sight: f64) -> Self {
        let (up, bearing, distance) = sun(unix, given::LATITUDE.value, given::LONGITUDE.value);
        Self::with([up, bearing, distance], celsius, hpa, haze(unix), sight)
    }
    fn with(
        [up, bearing, distance]: [f64; 3],
        celsius: f64,
        hpa: f64,
        haze: [f64; 2],
        sight: f64,
    ) -> Self {
        let column = Column::new(distance, celsius, hpa, haze);
        let (sin, cos) = (det::sin(up), det::cos(up));
        let mut picture = vec![[0.0; 3]; ROUND * UP];
        // Below this the brightest twilight is a thousandth of the plant's own lamps.
        if up > -0.21 {
            let glow = Glow::new(&column, up);
            for j in 0..UP {
                let height = 0.5 * PI * det::powi(j as f64 / (UP - 1) as f64, 2);
                let (c, flat) = (det::sin(height), det::cos(height));
                for a in 0..ROUND {
                    let across = flat * det::cos(PI * a as f64 / (ROUND - 1) as f64);
                    let angle = c * sin + across * cos;
                    // Depolarized Rayleigh scattering, and the haze's forward lobe, both for each steradian.
                    let d = given::AIR_DEPOLARIZES.value;
                    let g = d / (2.0 - d);
                    let by_air = 3.0 / (16.0 * PI * (1.0 + 2.0 * g))
                        * ((1.0 + 3.0 * g) + (1.0 - g) * angle * angle);
                    let by_haze = hg_pdf_cos(given::HAZE_FORWARD.value, angle) / (2.0 * PI);
                    let mut seen = [0.0; BANDS];
                    column.walk(2.0, c, 24, |h, t, dims, step| {
                        let sine = ((EARTH * sin + t * angle) / (EARTH + h)).clamp(-1.0, 1.0);
                        let light = column.sunlight(h, sine);
                        let many = glow.at(h, det::asin(sine));
                        let [air, haze, _] = column.at(h);
                        for i in 0..BANDS {
                            let (air, haze) = (
                                column.air[i] * air,
                                given::HAZE_KEEPS.value * column.haze[i] * haze,
                            );
                            seen[i] += dims[i]
                                * step
                                * (light[i] * (air * by_air + haze * by_haze)
                                    + many[i] * (air + haze));
                        }
                    });
                    picture[j * ROUND + a] = rgb(&seen).map(|v| v.max(0.0));
                }
            }
        }
        let sun = if sin > 0.0 {
            rgb(&column.sunlight(2.0, sin)).map(|v| v.max(0.0))
        } else {
            [0.0; 3]
        };
        let mut this = Self {
            up,
            bearing,
            sun,
            clear: [0.0; 3],
            dims: dimming(&column, sight),
            picture,
        };
        this.clear = this.level();
        this
    }
    /// The clear sky's light on level ground [lux].
    fn level(&self) -> [f64; 3] {
        let mut sum = [0.0; 3];
        for j in 0..UP - 1 {
            let h = |j: usize| 0.5 * PI * det::powi(j as f64 / (UP - 1) as f64, 2);
            let (low, high) = (det::sin(h(j)), det::sin(h(j + 1)));
            for a in 0..ROUND - 1 {
                let share = 0.5 * (high * high - low * low) * 2.0 * PI / (ROUND - 1) as f64;
                for k in 0..3 {
                    let corner = |j: usize, a: usize| self.picture[j * ROUND + a][k];
                    sum[k] += share
                        * 0.25
                        * (corner(j, a)
                            + corner(j, a + 1)
                            + corner(j + 1, a)
                            + corner(j + 1, a + 1));
                }
            }
        }
        sum
    }
    /// The light under clouds that cover a share of the sky: the sun's on a face square to it, the sky's on level ground,
    /// and the clouds' own as if they covered all of it [lux].
    #[must_use]
    pub fn under(&self, cover: f64) -> [[f64; 3]; 3] {
        let high = det::sin(self.up).max(0.0);
        let through = 1.0 - given::CLOUD_TAKES.value * det::pow(cover, given::CLOUD_POWER.value);
        let straight = self.sun.map(|v| v * through * (1.0 - cover * cover));
        let sky: [f64; 3] = core::array::from_fn(|k| {
            through * (self.clear[k] + self.sun[k] * high) - straight[k] * high
        });
        let cloud = core::array::from_fn(|k| {
            if cover > 0.0 {
                ((sky[k] - (1.0 - cover) * self.clear[k]) / cover).max(0.0)
            } else {
                0.0
            }
        });
        [straight, sky, cloud]
    }
}

/// The sky of an hour for the page. `HEAD` numbers: the way to the sun in the page's scene (3), its elevation and bearing
/// [degrees], the sun's light on a face square to it (3), the sky's on level ground (3), and the clouds' (3), the share
/// of the sky they cover and their base [m], what a metre of air takes
/// out of the light [1/m], the light on level ground [lux], `ROUND` and `UP`. Then the
/// clear sky's picture. Light is in units of the plant's own lamps: 1 is a white wall under `given::LAMP_LUX`.
#[must_use]
pub fn sky(unix: f64, celsius: f64, hpa: f64, cover: f64, base: f64, sight: f64) -> Vec<f32> {
    let sane = |v: f64, or: f64| if v.is_finite() { v } else { or };
    let sight = sane(sight, 16_093.0);
    let now = Sky::new(
        sane(unix, 0.0),
        sane(celsius, 20.0).clamp(-25.0, 48.0),
        sane(hpa, 1013.0).clamp(880.0, 1080.0),
        sight,
    );
    let cover = sane(cover, 0.0).clamp(0.0, 1.0);
    let [sun, sky, cloud] = now.under(cover);
    let unit = given::LAMP_LUX.value;
    let turn = now.bearing - given::VIEW.value * PI / 180.0;
    let (c, s) = (det::cos(now.up), det::sin(now.up));
    let mut out = vec![
        det::sin(turn) * c,
        s,
        -det::cos(turn) * c,
        now.up * 180.0 / PI,
        now.bearing * 180.0 / PI,
    ];
    for light in [sun, sky, cloud] {
        out.extend(light.map(|v| v / unit));
    }
    let lux = bright(sky) + bright(sun) * s.max(0.0);
    out.extend([
        cover,
        sane(base, 3000.0),
        now.dims,
        lux,
        ROUND as f64,
        UP as f64,
    ]);
    debug_assert_eq!(out.len(), HEAD);
    out.extend(now.picture.iter().flatten().map(|v| v * PI / unit));
    out.into_iter().map(|v| v as f32).collect()
}

/// Haze over open country in fair weather: its optical depth at 500 nm and how much more of the blue it takes.
const USUAL: [f64; 2] = [0.11, 1.27];
/// Light on level ground under a clear sky with the sun this many degrees up [lux].
#[must_use]
pub fn usual(degrees: f64) -> f64 {
    let up = degrees.to_radians();
    let sky = Sky::with([up, 0.0, 1.0], 15.0, 1013.0, USUAL, 16_093.0);
    bright(sky.clear) + bright(sky.sun) * det::sin(up).max(0.0)
}
/// The same as the US Naval Observatory computes it from measurements (`OBSERVATORY`), in the transcription of the R
/// package skylight.
#[must_use]
pub fn observatory(degrees: f64) -> f64 {
    let (u, x) = (det::sin(degrees.to_radians()), 753.661_56);
    let s = det::asin(x * det::cos(degrees.to_radians()) / (x + 1.0));
    let m = x * (det::cos(s) - u) + det::cos(s);
    133_775.0
        * (det::exp(-0.21 * m) * u
            + 0.0289 * det::exp(-0.042 * m) * (1.0 + (degrees + 90.0) * u / 57.295_779_51))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: f64 = 86_400.0;
    /// 2026-01-01T00:00Z.
    const YEAR: f64 = 1_767_225_600.0;

    #[test]
    fn the_sun_keeps_the_almanacs_dates() {
        // From the pole the sun's elevation is its declination: nought at the equinox of March 20, 14:46, and the tilt of
        // the Earth's axis at the solstice of June 21, 08:24.
        let pole = |day: f64, hour: f64| {
            sun(YEAR + day * DAY + hour * 3600.0, 90.0, 0.0)
                .0
                .to_degrees()
        };
        assert!(
            pole(78.0, 14.0 + 46.0 / 60.0).abs() < 0.01,
            "{}",
            pole(78.0, 14.77)
        );
        assert!(
            (pole(171.0, 8.4) - 23.436).abs() < 0.01,
            "{}",
            pole(171.0, 8.4)
        );
        // The page's dawn: twenty minutes before sunrise, and east by south.
        let (up, bearing, _) = sun(
            given::DAWN.value,
            given::LATITUDE.value,
            given::LONGITUDE.value,
        );
        println!(
            "dawn: the sun is at {:.2} degrees, bearing {:.1}",
            up.to_degrees(),
            bearing.to_degrees()
        );
        assert!(
            (-4.5..-3.5).contains(&up.to_degrees())
                && (113.0..115.5).contains(&bearing.to_degrees())
        );
    }

    /// By day within a quarter. In twilight it is twice as bright: the Observatory's figures are averages over real dusks,
    /// with clouds and dust below the horizon where this light has to pass, and this sky has none there.
    #[test]
    fn it_lights_the_ground_as_brightly_as_the_naval_observatory_says() {
        for (degrees, within) in [
            (-6.0, 2.2),
            (-4.0, 2.2),
            (-2.6, 2.0),
            (-0.8, 1.35),
            (2.0, 1.25),
            (5.0, 1.25),
            (10.0, 1.25),
            (20.0, 1.25),
            (40.0, 1.25),
            (60.0, 1.25),
            (80.0_f64, 1.25),
        ] {
            let (lux, measured) = (usual(degrees), observatory(degrees));
            let ratio = lux / measured;
            println!(
                "sun at {degrees:5.1}: {lux:9.2} lux, measured {measured:9.2}, ratio {ratio:.2}"
            );
            assert!(
                (1.0 / within..within).contains(&ratio),
                "{ratio} at {degrees}"
            );
        }
    }

    #[test]
    fn noon_is_blue_and_full_cloud_is_grey() {
        let noon = Sky::with([0.9, 3.0, 1.0], 25.0, 1013.0, USUAL, 16_093.0);
        for (what, at) in [
            ("overhead", (UP - 1) * ROUND),
            ("opposite the sun, half way up", 17 * ROUND + ROUND - 1),
            ("at the horizon", ROUND / 2),
        ] {
            println!("noon {what}: {:.0?} cd/m2", noon.picture[at]);
        }
        let away = noon.picture[17 * ROUND + ROUND - 1];
        assert!(away[2] > 2.0 * away[0], "{away:?}");
        println!("noon sun {:.0?} lux", noon.sun);
        for degrees in [5.0, 1.0, -1.0, -4.0_f64] {
            let sky = Sky::with(
                [degrees.to_radians(), 4.3, 1.0],
                25.0,
                1013.0,
                USUAL,
                16_093.0,
            );
            println!(
                "sun at {degrees}: under it {:.0?}, overhead {:.1?} cd/m2, sun {:.0?} lux",
                sky.picture[ROUND],
                sky.picture[(UP - 1) * ROUND],
                sky.sun
            );
        }
        // Under full cloud the sun casts no shadow and the ground keeps a quarter of the light.
        let [sun, sky, _] = noon.under(1.0);
        assert!(bright(sun) < 1.0e-9);
        let open = bright(noon.clear) + bright(noon.sun) * det::sin(0.9);
        assert!((bright(sky) / open - 0.25).abs() < 0.01);
        let head = sky_of_the_dawn();
        println!("dawn head {:?}", &head[..HEAD]);
        assert_eq!(head.len(), HEAD + 3 * ROUND * UP);
        assert!(head.iter().all(|v| v.is_finite()));
    }
    #[test]
    fn the_haze_is_nasas() {
        let january = haze(1_768_521_600.0);
        assert!(
            (january[0] - given::HAZE_JANUARY.value).abs() < 0.002
                && (january[1] - given::HAZE_EXPONENT.value).abs() < 0.02,
            "{january:?}"
        );
    }
    fn sky_of_the_dawn() -> Vec<f32> {
        super::sky(
            given::DAWN.value,
            given::DAWN_C.value,
            given::DAWN_P.value,
            0.0,
            3_000.0,
            8_047.0,
        )
    }
}
