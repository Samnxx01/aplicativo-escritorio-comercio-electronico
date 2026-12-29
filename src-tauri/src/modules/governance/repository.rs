use super::{
    interfaces::GovernanceRepository,
    models::{Assignment, GovernanceError, Scope},
};

// Sin sesión ni contrato remoto confirmado no se elige un modo por defecto.
pub struct PendingGovernance;

impl GovernanceRepository for PendingGovernance {
    fn current(&self) -> Result<Option<(Scope, Assignment)>, GovernanceError> {
        Ok(None)
    }
}
