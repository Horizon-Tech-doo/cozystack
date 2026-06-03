#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Claim {
    OrgRead, OrgManage, MembersRead, MembersManage, RolesManage, BillingManage,
    ProjectsRead, ProjectsCreate, ProjectsManage, AppsRead, AppsDeploy, AppsManage,
}
impl Claim {
    pub fn as_str(self) -> &'static str {
        use Claim::*;
        match self {
            OrgRead=>"org:read", OrgManage=>"org:manage", MembersRead=>"members:read",
            MembersManage=>"members:manage", RolesManage=>"roles:manage", BillingManage=>"billing:manage",
            ProjectsRead=>"projects:read", ProjectsCreate=>"projects:create", ProjectsManage=>"projects:manage",
            AppsRead=>"apps:read", AppsDeploy=>"apps:deploy", AppsManage=>"apps:manage",
        }
    }
    pub fn all() -> &'static [Claim] {
        use Claim::*;
        &[OrgRead,OrgManage,MembersRead,MembersManage,RolesManage,BillingManage,
          ProjectsRead,ProjectsCreate,ProjectsManage,AppsRead,AppsDeploy,AppsManage]
    }
    pub fn parse(s: &str) -> Option<Claim> { Claim::all().iter().copied().find(|c| c.as_str()==s) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_and_all() {
        assert_eq!(Claim::AppsDeploy.as_str(), "apps:deploy");
        assert_eq!(Claim::parse("apps:deploy"), Some(Claim::AppsDeploy));
        assert_eq!(Claim::parse("nope"), None);
        assert_eq!(Claim::all().len(), 12);
    }
}
