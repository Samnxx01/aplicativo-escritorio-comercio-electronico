use super::{
    interfaces::GovernanceRepository,
    models::{DesktopStatus, GovernanceError},
};

pub struct DesktopService(Box<dyn GovernanceRepository>);

impl DesktopService {
    pub fn new(repository: Box<dyn GovernanceRepository>) -> Self {
        Self(repository)
    }

    pub fn status(&self) -> Result<DesktopStatus, GovernanceError> {
        let Some((active, policy)) = self.0.current()? else {
            return Ok(DesktopStatus::Pending {
                mode: (),
                establishment: (),
            });
        };
        if active.tenant.trim().is_empty()
            || active.establishment.trim().is_empty()
            || active != policy.scope
        {
            return Err(GovernanceError::InvalidScope);
        }
        Ok(DesktopStatus::Ready {
            mode: policy.mode,
            establishment: active.establishment,
        })
    }
}

#[cfg(test)]
mod tests;
