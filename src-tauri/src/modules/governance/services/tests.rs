use super::*;
use crate::modules::governance::{
    models::{Assignment, Mode, Scope},
    repository::PendingGovernance,
};
use serde_json::json;

struct Fixture(&'static str, &'static str, Mode);
impl GovernanceRepository for Fixture {
    fn current(&self) -> Result<Option<(Scope, Assignment)>, GovernanceError> {
        let active = Scope {
            tenant: "t1".into(),
            establishment: "s1".into(),
        };
        let scope = Scope {
            tenant: self.0.into(),
            establishment: self.1.into(),
        };
        Ok(Some((
            active,
            Assignment {
                scope,
                mode: self.2,
                lan_base: matches!(self.2, Mode::HybridLan)
                    .then(|| "https://192.168.1.8/api".into()),
            },
        )))
    }
}

#[test]
fn pending_never_defaults_to_cloud() {
    let value = DesktopService::new(Box::new(PendingGovernance))
        .status()
        .unwrap();
    assert_eq!(
        json!(value),
        json!({"state":"pending","mode":null,"establishment":null})
    );
}

#[test]
fn both_modes_share_the_same_ipc_contract() {
    for (mode, label) in [(Mode::Cloud, "CLOUD"), (Mode::HybridLan, "HYBRID_LAN")] {
        let value = DesktopService::new(Box::new(Fixture("t1", "s1", mode)))
            .status()
            .unwrap();
        assert_eq!(
            json!(value),
            json!({"state":"ready","mode":label,"establishment":"s1"})
        );
    }
}

#[test]
fn reject_cross_tenant_and_cross_establishment() {
    for (tenant, site) in [("t2", "s1"), ("t1", "s2")] {
        let service = DesktopService::new(Box::new(Fixture(tenant, site, Mode::HybridLan)));
        assert!(matches!(
            service.status(),
            Err(GovernanceError::InvalidScope)
        ));
    }
}

#[test]
fn no_implicit_cloud_fallback_or_lan_override() {
    let mut assignment = Assignment {
        scope: Scope {
            tenant: "t1".into(),
            establishment: "s1".into(),
        },
        mode: Mode::HybridLan,
        lan_base: None,
    };
    assert_eq!(
        destination(&assignment),
        Err(GovernanceError::InvalidDestination)
    );
    assignment.lan_base = Some("https://10.0.0.7/api".into());
    assert_eq!(
        destination(&assignment).unwrap().origin(),
        "https://10.0.0.7"
    );
    assignment.mode = Mode::Cloud;
    assert_eq!(
        destination(&assignment),
        Err(GovernanceError::InvalidDestination)
    );
}
