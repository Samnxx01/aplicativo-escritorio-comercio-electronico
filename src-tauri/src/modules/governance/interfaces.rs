use super::models::{Assignment, GovernanceError, Scope};

pub trait GovernanceRepository: Send + Sync {
    // El adaptador debe leer sesión y autorización en un mismo contexto.
    fn current(&self) -> Result<Option<(Scope, Assignment)>, GovernanceError>;
}
