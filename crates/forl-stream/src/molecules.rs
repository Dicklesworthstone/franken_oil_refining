//! Attributed material written as molecules (§14.13, BD-376.3). It takes a proof.

use super::*;
use forl_basis::realizability::{
    MolecularTarget, Realizability, RealizabilityOracle, RealizabilityWitness, SubaccountBound,
};
use forl_types::{Refusal, RegistryError};

#[derive(Debug, Eq, PartialEq)]
pub enum MoleculeError<E> {
    /// Refusal 105: no whole amounts of these molecules are the material of this slot. It stays what it is.
    NotRealizable(ComponentIx),
    /// The oracle's own error: the witness proves nothing, neither the one nor the other.
    NoProof(E),
    Inventory(InventoryError),
}

impl<E: std::fmt::Debug> MoleculeError<E> {
    /// Nothing comes back for a witness that proves nothing or for an error of the inventory itself.
    ///
    /// # Errors
    ///
    /// The catalogue does not know the code.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RegistryError> {
        if !matches!(self, Self::NotRealizable(_)) {
            return Ok(None);
        }
        let subcase = Some("molecular_realizability_failed");
        Refusal::new(105, subcase, "forl-stream", format!("{self:?}")).map(Some)
    }
}

impl StreamInventory {
    /// This stream with the material of one attributed slot written as whole µmol of the candidates, beside what it has of them.
    ///
    /// The witness is a composition, or a proof that there is none. The oracle checks it against each element and bound, and the
    /// atoms are counted again here, with the ash that no molecule has. Organic chlorine stands in an account of its own, so what
    /// has some is no mixture of these molecules either.
    ///
    /// # Errors
    ///
    /// 105 if there is no such mixture. The stream itself never changes.
    pub fn as_molecules<O: RealizabilityOracle>(
        &self,
        layout: &ComponentLayout,
        lump: ComponentIx,
        candidates: &[ComponentIx],
        bounds: &[SubaccountBound<'_>],
        oracle: &O,
        witness: RealizabilityWitness<'_>,
    ) -> Result<Self, MoleculeError<O::Error>> {
        use MoleculeError::*;
        if layout.digest() != self.layout_digest() {
            return Err(Inventory(InventoryError::LayoutMismatch));
        }
        let Some(MaterialAmount::Attributed { bulk_umol, .. }) = self.rows().get(&lump) else {
            return Err(Inventory(InventoryError::ComponentKind(lump)));
        };
        let mut atoms: Vec<_> = BULK_ELEMENTS.into_iter().zip(*bulk_umol).collect();
        atoms.sort_unstable();
        let target = MolecularTarget {
            candidates,
            atoms: &atoms,
            bounds,
        };
        let amounts = match &witness {
            RealizabilityWitness::Composition(amounts) => *amounts,
            _ => &[],
        };
        let verdict = oracle.verify(layout, &target, witness).map_err(NoProof)?;
        let chlorine = TraceAccount::OrganicChlorine(lump);
        if verdict != Realizability::Realizable
            || amounts.iter().any(|&umol| umol < 0)
            || self.traces().contains_key(&chlorine)
        {
            return Err(NotRealizable(lump));
        }
        let others = self.rows().keys().copied().filter(|ix| *ix != lump);
        let others = self.part(others, self.traces().keys().copied());
        let mut rows = others.rows().to_map();
        for (&ix, &more) in candidates
            .iter()
            .zip(amounts)
            .filter(|(_, more)| **more > 0)
        {
            let none = MaterialAmount::Species {
                umol: 0,
                carry_nmol: 0,
            };
            let MaterialAmount::Species { umol, .. } = rows.entry(ix).or_insert(none) else {
                return Err(Inventory(InventoryError::ComponentKind(ix)));
            };
            let sum = umol.checked_add(more);
            *umol = sum.ok_or(Inventory(InventoryError::Overflow))?;
        }
        let written = Self::assembled(
            self.split_columns(),
            rows.into(),
            others.traces().clone(),
            others.structure().cloned(),
        );
        let elements = |stream: &Self| stream.elements(layout).map_err(Inventory);
        if elements(&written)? != elements(self)? {
            return Err(NotRealizable(lump));
        }
        Ok(written)
    }
}
