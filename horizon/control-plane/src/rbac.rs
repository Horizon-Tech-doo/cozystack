use crate::claims::Claim;
pub fn clusterrole_name(c: Claim) -> String { format!("horizon-claim-{}", c.as_str().replace(':', "-")) }

#[derive(Debug, PartialEq)]
pub struct RoleBindingSpec { pub namespace: String, pub cluster_role: String, pub subject_group: String, pub name: String }

pub fn rolebindings_for(claims: &[Claim], namespace: &str, subject_group: &str) -> Vec<RoleBindingSpec> {
    claims.iter().map(|c| RoleBindingSpec {
        namespace: namespace.to_string(),
        cluster_role: clusterrole_name(*c),
        subject_group: subject_group.to_string(),
        name: format!("horizon-{}-{}", subject_group.replace([':','/'],"-"), c.as_str().replace(':',"-")),
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*; use crate::claims::Claim;
    #[test]
    fn clusterrole_name_and_bindings() {
        assert_eq!(clusterrole_name(Claim::AppsDeploy), "horizon-claim-apps-deploy");
        let rb = rolebindings_for(&[Claim::AppsRead, Claim::AppsDeploy], "tenant-acme-default", "kc-group:acme:Member");
        assert_eq!(rb.len(), 2);
        assert_eq!(rb[0].namespace, "tenant-acme-default");
        assert_eq!(rb[0].cluster_role, "horizon-claim-apps-read");
        assert_eq!(rb[0].subject_group, "kc-group:acme:Member");
    }
}
