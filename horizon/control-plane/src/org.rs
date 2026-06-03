#[derive(Debug, PartialEq)]
pub enum OrgResolution { Personal, Domain { slug: String } }

pub fn default_public_domains() -> Vec<String> {
    ["gmail.com","outlook.com","hotmail.com","yahoo.com","icloud.com","proton.me","gmx.com"]
        .iter().map(|s| s.to_string()).collect()
}
pub fn slugify(s: &str) -> String {
    let mut out = String::new(); let mut prev_dash = false;
    for ch in s.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() { out.push(ch); prev_dash=false; }
        else if !prev_dash && !out.is_empty() { out.push('-'); prev_dash=true; }
    }
    out.trim_matches('-').to_string()
}
pub fn resolve_org(email: &str, public_domains: &[String]) -> OrgResolution {
    let domain = email.rsplit('@').next().unwrap_or("").to_lowercase();
    if domain.is_empty() || public_domains.iter().any(|d| d == &domain) { OrgResolution::Personal }
    else { OrgResolution::Domain { slug: slugify(&domain) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn personal_vs_domain() {
        assert!(matches!(resolve_org("a@gmail.com", &default_public_domains()), OrgResolution::Personal));
        match resolve_org("a@horizon-tech.io", &default_public_domains()) {
            OrgResolution::Domain { slug } => assert_eq!(slug, "horizon-tech-io"),
            _ => panic!("expected domain org"),
        }
    }
    #[test]
    fn slugify_rules() { assert_eq!(slugify("Horizon Tech.io"), "horizon-tech-io"); }
}
