use crate::claims::Claim;
pub fn builtin_claims(role: &str) -> Option<Vec<Claim>> {
    use Claim::*;
    Some(match role {
        "Owner" => Claim::all().to_vec(),
        "Member" => vec![OrgRead,MembersRead,ProjectsRead,ProjectsCreate,AppsRead,AppsDeploy,AppsManage],
        "Viewer" => Claim::all().iter().copied().filter(|c| c.as_str().ends_with(":read")).collect(),
        _ => return None,
    })
}
pub fn validate_claim_strings(claims: &[String]) -> Result<Vec<Claim>, String> {
    claims.iter().map(|s| Claim::parse(s).ok_or_else(|| format!("unknown claim: {s}"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*; use crate::claims::Claim;
    #[test]
    fn builtin_bundles() {
        assert_eq!(builtin_claims("Owner").unwrap().len(), 12);
        let m = builtin_claims("Member").unwrap();
        assert!(m.contains(&Claim::AppsDeploy) && m.contains(&Claim::ProjectsCreate) && !m.contains(&Claim::MembersManage));
        assert!(builtin_claims("Viewer").unwrap().iter().all(|c| c.as_str().ends_with(":read")));
        assert!(builtin_claims("Nope").is_none());
    }
    #[test]
    fn custom_role_rejects_unknown_claim() {
        assert!(validate_claim_strings(&["apps:deploy".into(),"bogus".into()]).is_err());
        assert!(validate_claim_strings(&["apps:read".into()]).is_ok());
    }
}
