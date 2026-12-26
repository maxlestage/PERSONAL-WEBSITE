//! Les étapes du parcours : les postes et les formations du CV.

use portfolio_core::Result;
use serde::Deserialize;

use crate::check_text;
use crate::cv::Text;

/// Un poste ou une formation.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// L'entreprise ou l'école : un nom propre, commun aux trois langues.
    pub organization: String,
    pub role: Text,
    pub period: Text,
    #[serde(default)]
    pub location: Option<Text>,
    /// Le poste raconté en quelques phrases, pour l'accueil.
    #[serde(default)]
    pub story: Option<Text>,
    #[serde(default)]
    pub details: Vec<Text>,
    #[serde(default)]
    pub stack: Vec<String>,
}

impl Step {
    pub(crate) fn check(&self, file: &str) -> Result<()> {
        check_text(file, "organization", &self.organization)?;
        self.role.check(file, "role")?;
        self.period.check(file, "period")?;
        if let Some(location) = &self.location {
            location.check(file, "location")?;
        }
        if let Some(story) = &self.story {
            story.check(file, "story")?;
        }
        for detail in &self.details {
            detail.check(file, "details")?;
        }
        for name in &self.stack {
            check_text(file, "stack", name)?;
        }
        Ok(())
    }
}
