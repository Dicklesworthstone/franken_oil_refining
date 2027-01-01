//! What gauge, thermometer and laboratory say of a cargo, and the volumes that follow from it (plan section 20.5, MPMS 12): observed, standard and net
//! volume, and its mass in air.
//!
//! Each of the ten numbers is a [`Claim`]. Five were read, and they name the record that they were read from. The other five are worked out, and each names the
//! numbers that it was worked out from. None of them is the mass that moved: that is the farm's own, and exact. Where both differ, somebody has to ask why.

use forl_claim::{
    Additivity, Claim, ClaimError, ClaimOrigin, EdgeKind, EpistemicTag, EvidenceLane, Parent,
    Statement, SubjectWorld, Vouch,
};
use forl_qty::{
    Amount, BasisVolumeAmount, CustodyStatus, DensityDim, Licensed, MassDim, MassMedium,
    MeasureUnitId, MicroBblUnit, NoBasis, Observed, QtyError, Quantity, Rational,
    ReportingConvention, TableScope, VcfRuleCard, to_gov, to_gsv,
};
use forl_types::{AxisStamp, C1Float, Digest32, Refusal, RightsLabel};

/// Cubic meters in a barrel. numbers: exact
const M3_IN_A_BBL: f64 = 0.158_987_294_928;

/// What was read.
#[derive(Clone, Debug, PartialEq)]
pub struct Gauged {
    /// All that the tank holds, or that ran through the meter, at the temperature that it had.
    pub tov: BasisVolumeAmount,
    /// Water that lies below the oil.
    pub free_water: Amount<MicroBblUnit>,
    /// At 60 °F.
    pub density_60: Quantity<DensityDim, NoBasis>,
    /// Above the pressure of the air.
    pub gauge_psi: f64,
    /// CTSh: how much larger the tank's steel is than when it was strapped. 1 for a meter.
    pub shell: Rational,
    /// Sediment and water in the oil, as a fraction of its gross standard volume.
    pub sediment_and_water: Rational,
}

/// Who says it, of what, and for when.
#[derive(Clone, Copy)]
pub struct Witness<'a> {
    pub subject: &'a str,
    pub world: &'a SubjectWorld,
    pub lane: EvidenceLane,
    /// The sheet or the meter's own record. `vouch` has to know it.
    pub record: Digest32,
    pub authority: &'a str,
    pub time: &'a AxisStamp,
    pub vouch: &'a dyn Vouch,
}

/// By which cards the volume is corrected to 60 °F, and in what air it is weighed.
#[derive(Clone, Copy)]
pub struct Correction<'a> {
    pub open: &'a VcfRuleCard,
    /// The operator's own table. Without it no volume has custody grade.
    pub licensed: Option<Licensed<'a>>,
    pub scope: TableScope,
    pub convention: &'a ReportingConvention,
    pub air: MassMedium,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MeasurementError {
    Quantity(QtyError),
    Claim(ClaimError),
}

impl From<QtyError> for MeasurementError {
    fn from(error: QtyError) -> Self {
        Self::Quantity(error)
    }
}

impl From<ClaimError> for MeasurementError {
    fn from(error: ClaimError) -> Self {
        Self::Claim(error)
    }
}

impl std::fmt::Display for MeasurementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Quantity(error) => error.fmt(f),
            Self::Claim(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for MeasurementError {}

/// The ten numbers of a custody transfer. Only [`CustodyMeasurement::of`] makes one, so none is missing and each follows from those before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustodyMeasurement {
    tov: Claim<BasisVolumeAmount>,
    free_water: Claim<i128>,
    gov: Claim<BasisVolumeAmount>,
    ctsh: Claim<Rational>,
    ctpl: Claim<Rational>,
    csw: Claim<Rational>,
    gsv: Claim<BasisVolumeAmount>,
    nsv: Claim<BasisVolumeAmount>,
    density_60: Claim<C1Float>,
    mass_in_air: Claim<C1Float>,
    grade: CustodyStatus,
    refusal: Option<Refusal>,
}

impl Witness<'_> {
    fn says<T: forl_claim::ClaimPayload>(
        &self,
        what: &str,
        value: T,
        rights: &RightsLabel,
    ) -> Statement<T> {
        Statement {
            subject: self.subject.to_owned(),
            prop_key: what.to_owned(),
            support: "custody transfer".to_owned(),
            // No volume is summed as if it were conserved (INV-SP-02).
            additivity: Additivity::Refuse,
            value,
            epistemic: EpistemicTag::Known,
            validity_box: "none".to_owned(),
            rights: rights.clone(),
            authority: self.authority.to_owned(),
            time: self.time.clone(),
            supersedes: None,
        }
    }

    fn read<T: forl_claim::ClaimPayload>(
        &self,
        what: &str,
        value: T,
    ) -> Result<Claim<T>, ClaimError> {
        let origin = ClaimOrigin::InstrumentOrLabQa {
            record: self.record,
            lane: self.lane,
            subject: self.world.clone(),
            observation_class: None,
            pilot_tenant: None,
        };
        let says = self.says(what, value, &RightsLabel::default());
        Claim::from_origin(origin, says, None, self.vouch)
    }

    fn worked_out<T: forl_claim::ClaimPayload>(
        &self,
        what: &str,
        value: T,
        rights: &RightsLabel,
        from: Vec<Parent>,
    ) -> Result<Claim<T>, ClaimError> {
        let origin = ClaimOrigin::DeterministicTransform {
            parents: from,
            subject: self.world.clone(),
        };
        Claim::from_origin(origin, self.says(what, value, rights), None, self.vouch)
    }
}

fn by<T: forl_claim::ClaimPayload>(claim: &Claim<T>) -> Parent {
    claim.parent(EdgeKind::NumericDependency)
}

impl CustodyMeasurement {
    /// Refuses what the volume stages and the cards refuse: a stage out of turn or corrected twice (105), a reading outside the card's box (106). A volume
    /// without the operator's table is given all the same and says that it has no custody grade; if a ticket was asked for, [`Self::refusal`] has the 209.
    pub fn of(
        gauged: &Gauged,
        correction: &Correction<'_>,
        witness: &Witness<'_>,
    ) -> Result<Self, MeasurementError> {
        let gov = to_gov(&gauged.tov, gauged.free_water)?;
        let seen = Observed {
            gov: gov.clone(),
            density_60: gauged.density_60.clone(),
            gauge_psi: gauged.gauge_psi,
            shell: gauged.shell,
        };
        let gross = to_gsv(
            &seen,
            correction.convention,
            correction.scope,
            correction.open,
            correction.licensed.as_ref(),
        )?;
        let net = gross.net(gauged.sediment_and_water)?;
        let csw = Rational::from_int(1).checked_sub(gauged.sediment_and_water)?;
        let liquid = &gauged.density_60;
        let density = liquid.unit().row().to_base(liquid.value());
        let barrels = net.volume().amount.value() as f64 / 1e6; // numbers: exact
        let kilogram = MeasureUnitId::parse("kg").map_err(|_| QtyError::InvalidDomain {
            field: "mass_in_air",
            detail: "no kilogram among the units",
        })?;
        let mass = barrels * M3_IN_A_BBL * density;
        let mass = Quantity::<MassDim, _>::new(mass, kilogram, MassMedium::Vacuum)?;
        let weighed = mass.in_air(correction.air, liquid)?;

        let free = RightsLabel::default();
        let rights = gross.rights();
        let tov = witness.read("total observed volume", gauged.tov.clone())?;
        let free_water = witness.read("free water, ubbl", gauged.free_water.value())?;
        let density_60 = witness.read("density at 60 degF, kg/m3", C1Float::new(density))?;
        let ctsh = witness.read("CTSh", gauged.shell)?;
        let csw = witness.read("CSW", csw)?;
        let from = vec![by(&tov), by(&free_water)];
        let gov = witness.worked_out("gross observed volume", gov, &free, from)?;
        let from = vec![by(&tov), by(&density_60)];
        let ctpl = witness.worked_out("CTPL", gross.factor(), rights, from)?;
        let from = vec![by(&gov), by(&ctsh), by(&ctpl)];
        let gsv = gross.volume().clone();
        let gsv = witness.worked_out("gross standard volume", gsv, rights, from)?;
        let from = vec![by(&gsv), by(&csw)];
        let nsv = witness.worked_out("net standard volume", net.volume().clone(), rights, from)?;
        let from = vec![by(&nsv), by(&density_60)];
        let weighed = C1Float::new(weighed.value());
        let mass_in_air = witness.worked_out("mass in air, kg", weighed, rights, from)?;
        Ok(Self {
            tov,
            free_water,
            gov,
            ctsh,
            ctpl,
            csw,
            gsv,
            nsv,
            density_60,
            mass_in_air,
            grade: gross.custody().clone(),
            refusal: gross.refusal().cloned(),
        })
    }

    pub fn tov(&self) -> &Claim<BasisVolumeAmount> {
        &self.tov
    }
    /// In millionths of a barrel, as warm as the tank.
    pub fn free_water(&self) -> &Claim<i128> {
        &self.free_water
    }
    pub fn gov(&self) -> &Claim<BasisVolumeAmount> {
        &self.gov
    }
    pub fn ctsh(&self) -> &Claim<Rational> {
        &self.ctsh
    }
    /// For temperature and pressure together.
    pub fn ctpl(&self) -> &Claim<Rational> {
        &self.ctpl
    }
    /// What sediment and water leave of a volume.
    pub fn csw(&self) -> &Claim<Rational> {
        &self.csw
    }
    pub fn gsv(&self) -> &Claim<BasisVolumeAmount> {
        &self.gsv
    }
    pub fn nsv(&self) -> &Claim<BasisVolumeAmount> {
        &self.nsv
    }
    pub fn density_60(&self) -> &Claim<C1Float> {
        &self.density_60
    }
    pub fn mass_in_air(&self) -> &Claim<C1Float> {
        &self.mass_in_air
    }
    /// Whether the volumes may stand on a ticket of custody grade, and by which table, or why not.
    pub fn grade(&self) -> &CustodyStatus {
        &self.grade
    }
    /// 209 if a custody ticket was asked for and no table of the operator's counts.
    pub fn refusal(&self) -> Option<&Refusal> {
        self.refusal.as_ref()
    }

    /// The ten claims by their digests, in the plan's order.
    pub fn ids(&self) -> [Digest32; 10] {
        [
            self.tov.id(),
            self.free_water.id(),
            self.gov.id(),
            self.ctsh.id(),
            self.ctpl.id(),
            self.csw.id(),
            self.gsv.id(),
            self.nsv.id(),
            self.density_60.id(),
            self.mass_in_air.id(),
        ]
        .map(|id| id.0)
    }
}
