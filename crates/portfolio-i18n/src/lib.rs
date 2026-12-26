//! Les langues et les textes d'interface du site.
//!
//! Chaque langue remplit la même structure [`Texts`] : une traduction oubliée ne
//! compile pas.

#![forbid(unsafe_code)]

mod en;
mod es;
mod fr;
pub mod locale;

pub use locale::Locale;

/// Les textes d'interface d'une langue.
///
/// Les tableaux suivent l'ordre des énumérations correspondantes : sections du
/// site, catégories et états des projets.
#[derive(Debug)]
pub struct Texts {
    pub sections: [&'static str; 9],
    pub section_leads: [&'static str; 9],
    pub categories: [&'static str; 9],
    pub statuses: [&'static str; 5],
    pub skip: &'static str,
    pub nav_label: &'static str,
    pub menu: &'static str,
    pub close_menu: &'static str,
    pub language: &'static str,
    pub theme: &'static str,
    pub back_to_top: &'static str,
    pub breadcrumb: &'static str,
    pub new_tab: &'static str,
    pub headlines: Headlines,
    pub curriculum: &'static str,
    pub read_cv: &'static str,
    /// Annonce les projets qui ne sont pas mis en avant.
    pub also: &'static str,
    pub hero_lead: &'static str,
    pub hero_projects: &'static str,
    pub all_projects: &'static str,
    pub search: &'static str,
    pub technology: &'static str,
    pub category: &'static str,
    pub status: &'static str,
    pub all: &'static str,
    pub sort: &'static str,
    pub sort_featured: &'static str,
    pub sort_name: &'static str,
    /// `{}` est remplacé par le nombre de projets.
    pub results: &'static str,
    pub no_results: &'static str,
    pub goals: &'static str,
    pub problem: &'static str,
    pub architecture: &'static str,
    pub features: &'static str,
    pub gallery: &'static str,
    pub gallery_empty: &'static str,
    pub updated: &'static str,
    pub unknown: &'static str,
    pub repository: &'static str,
    pub website: &'static str,
    pub documentation: &'static str,
    pub related_projects: &'static str,
    pub related_articles: &'static str,
    pub published: &'static str,
    pub contents: &'static str,
    pub tags: &'static str,
    pub feed: &'static str,
    /// `{}` est remplacé par le nom de la langue affichée à la place.
    pub unavailable: &'static str,
    pub approach: &'static str,
    pub philosophy: &'static str,
    pub source: &'static str,
    pub profile: &'static str,
    pub experience: &'static str,
    pub education: &'static str,
    pub more_about: &'static str,
    pub full_career: &'static str,
    pub all_technologies: &'static str,
    pub all_articles: &'static str,
    pub other_experience: &'static str,
    pub strengths: &'static str,
    pub spoken_languages: &'static str,
    pub interests: &'static str,
    pub email: &'static str,
    pub on_this_page: &'static str,
    pub at_a_glance: &'static str,
    pub positions: &'static str,
    pub site_languages: &'static str,
    pub site_languages_list: &'static str,
    pub up_next: &'static str,
    pub source_code: &'static str,
    pub site_plan: &'static str,
    pub write_to_me: &'static str,
    pub offline_title: &'static str,
    pub offline_text: &'static str,
    pub not_found_title: &'static str,
    pub not_found_text: &'static str,
    pub back_home: &'static str,
    pub legal_notice: &'static str,
    pub legal_notice_text: &'static str,
    pub privacy: &'static str,
    pub privacy_text: &'static str,
    pub credits: &'static str,
    pub credits_text: &'static str,
    pub licenses: &'static str,
    pub licenses_text: &'static str,
}

/// La phrase qui ouvre chaque partie du CV de l'accueil.
#[derive(Debug)]
pub struct Headlines {
    pub profile: &'static str,
    pub experience: &'static str,
    pub before: &'static str,
    pub education: &'static str,
    pub skills: &'static str,
    pub projects: &'static str,
    pub approach: &'static str,
    pub strengths: &'static str,
    pub languages: &'static str,
    pub journal: &'static str,
    pub contact: &'static str,
}

impl Locale {
    /// Les textes d'interface de la langue.
    pub fn texts(self) -> &'static Texts {
        match self {
            Locale::Fr => &fr::TEXTS,
            Locale::En => &en::TEXTS,
            Locale::Es => &es::TEXTS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_text_is_empty() {
        for locale in Locale::ALL {
            let all = format!("{:?}", locale.texts());
            assert!(!all.contains("\"\""), "{locale:?}");
        }
    }

    #[test]
    fn placeholders_are_kept() {
        for locale in Locale::ALL {
            let t = locale.texts();
            for text in [t.results, t.unavailable] {
                assert_eq!(text.matches("{}").count(), 1, "{locale:?}: {text}");
            }
        }
    }

    #[test]
    fn leads_are_translated() {
        let [fr, en, es] = Locale::ALL.map(|l| l.texts().section_leads);
        for i in 0..fr.len() {
            assert!(fr[i] != en[i] && en[i] != es[i] && fr[i] != es[i]);
        }
    }
}
