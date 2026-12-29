use super::{
    interfaces::GovernanceRepository,
    models::{Assignment, DesktopStatus, GovernanceError, Mode},
};

use crate::infrastructure::http::ApiBase;

fn destination(policy: &Assignment) -> Result<ApiBase, GovernanceError> {
    match (policy.mode, policy.lan_base.as_deref()) {
        (Mode::Cloud, None) => ApiBase::cloud(),
        (Mode::HybridLan, Some(url)) => ApiBase::lan(url),
        _ => Err("CONFIG"),
    }
    .map_err(|_| GovernanceError::InvalidDestination)
}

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
        destination(&policy)?;
        Ok(DesktopStatus::Ready {
            mode: policy.mode,
            establishment: active.establishment,
        })
    }
}

#[cfg(test)]
mod tests;
