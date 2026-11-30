use crate::core::models::{ExtractionKind, SkillCategory, SourceType};
use once_cell::sync::Lazy;
use regex::Regex;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct ExtractedScalar {
    pub field_key: String,
    pub value: String,
    pub extraction_kind: ExtractionKind,
    pub confidence: f64,
    pub needs_review: bool,
}

#[derive(Debug, Clone)]
pub struct ExtractedExperience {
    pub organization: String,
    pub designation: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub is_current: bool,
    pub industry: Option<String>,
    pub responsibilities: Vec<String>,
    pub achievements: Vec<String>,
    pub projects: Vec<String>,
    pub extraction_kind: ExtractionKind,
    pub confidence: f64,
    pub needs_review: bool,
}

#[derive(Debug, Clone)]
pub struct ExtractedEducation {
    pub institution: String,
    pub qualification: String,
    pub field_of_study: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub extraction_kind: ExtractionKind,
    pub confidence: f64,
    pub needs_review: bool,
}

#[derive(Debug, Clone)]
pub struct ExtractedSkill {
    pub name: String,
    pub category: SkillCategory,
    pub extraction_kind: ExtractionKind,
    pub confidence: f64,
    pub needs_review: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ParsedResume {
    pub scalars: Vec<ExtractedScalar>,
    pub experiences: Vec<ExtractedExperience>,
    pub educations: Vec<ExtractedEducation>,
    pub skills: Vec<ExtractedSkill>,
}

static EMAIL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}\b").expect("valid email regex")
});

static PHONE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?x)(?:\+?\d{1,3}[\s\-\.]?)?(?:\(?\d{3}\)?[\s\-\.]?)\d{3}[\s\-\.]?\d{4}")
        .expect("valid phone regex")
});

static LINKEDIN_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:https?://)?(?:www\.)?linkedin\.com/in/[a-z0-9\-_%]+/?")
        .expect("valid linkedin regex")
});

static DATE_RANGE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)((?:jan|feb|mar|apr|may|jun|jul|aug|sep|sept|oct|nov|dec)[a-z]*\.?\s+\d{4}|\b(?:19|20)\d{2}\b)\s*(?:-|–|—|to)\s*((?:jan|feb|mar|apr|may|jun|jul|aug|sep|sept|oct|nov|dec)[a-z]*\.?\s+\d{4}|\b(?:19|20)\d{2}\b|present|current|now)",
    )
    .expect("valid date range regex")
});

static YEAR_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\b(19|20)\d{2}\b").expect("valid year regex"));

static ACHIEVEMENT_METRIC_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(\d+%|\$\d+|\d+x\b|\breduced\b|\bincreased\b|\bgrew\b|\bimproved\b|\bdelivered\b|\blaunched\b|\bsaved\b)")
        .expect("valid achievement regex")
});

static LOCATION_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b([A-Z][a-zA-Z\s]{1,25},\s*(?:[A-Z]{2}|India|USA|United States|UK|United Kingdom|Canada|Germany|Singapore|Australia|Remote))\b")
        .expect("valid location regex")
});

const KNOWN_TOOLS: &[&str] = &[
    "git", "docker", "kubernetes", "aws", "azure", "gcp", "terraform", "jira", "figma",
    "postgresql", "postgres", "mysql", "sqlite", "mongodb", "redis", "kafka", "vite",
    "webpack", "github actions", "jenkins", "linux", "tableau", "power bi", "excel",
    "vs code", "notion", "postman", "graphql", "tauri", "prisma", "supabase",
];

const KNOWN_FUNCTIONAL: &[&str] = &[
    "product management", "project management", "agile", "scrum", "stakeholder management",
    "strategy", "leadership", "mentoring", "system design", "architecture", "roadmap",
    "data analysis", "user research", "go-to-market", "operations", "budgeting",
    "cross-functional", "program management", "business analysis", "team leadership",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Header,
    Summary,
    Experience,
    Education,
    Skills,
    Certifications,
    Projects,
    Other,
}

/// Deterministic, offline structured resume & LinkedIn PDF parser.
/// Preserves explicit vs. inferred distinctions and never fabricates missing data.
pub fn parse_resume_text(raw_text: &str, source_type: &SourceType) -> ParsedResume {
    let mut parsed = ParsedResume::default();
    let lines: Vec<String> = raw_text
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    if lines.is_empty() {
        return parsed;
    }

    // 1. Extract explicit contact scalars across top/full document
    if let Some(m) = EMAIL_RE.find(raw_text) {
        parsed.scalars.push(ExtractedScalar {
            field_key: "email".to_string(),
            value: m.as_str().to_string(),
            extraction_kind: ExtractionKind::Explicit,
            confidence: 0.96,
            needs_review: false,
        });
    }

    if let Some(m) = PHONE_RE.find(raw_text) {
        parsed.scalars.push(ExtractedScalar {
            field_key: "phone".to_string(),
            value: m.as_str().trim().to_string(),
            extraction_kind: ExtractionKind::Explicit,
            confidence: 0.90,
            needs_review: false,
        });
    }

    if let Some(m) = LINKEDIN_RE.find(raw_text) {
        let raw_url = m.as_str();
        let normalized = if raw_url.starts_with("http") {
            raw_url.to_string()
        } else {
            format!("https://{raw_url}")
        };
        parsed.scalars.push(ExtractedScalar {
            field_key: "linkedin_url".to_string(),
            value: normalized,
            extraction_kind: ExtractionKind::Explicit,
            confidence: 0.95,
            needs_review: false,
        });
    }

    // 2. Partition lines into sections
    let mut current_section = Section::Header;
    let mut header_lines: Vec<String> = Vec::new();
    let mut summary_lines: Vec<String> = Vec::new();
    let mut experience_lines: Vec<String> = Vec::new();
    let mut education_lines: Vec<String> = Vec::new();
    let mut skill_lines: Vec<String> = Vec::new();
    let mut cert_lines: Vec<String> = Vec::new();
    let mut project_lines: Vec<String> = Vec::new();

    for line in &lines {
        if let Some(next_sec) = detect_section_heading(line) {
            current_section = next_sec;
            continue;
        }
        match current_section {
            Section::Header => header_lines.push(line.clone()),
            Section::Summary => summary_lines.push(line.clone()),
            Section::Experience => experience_lines.push(line.clone()),
            Section::Education => education_lines.push(line.clone()),
            Section::Skills => skill_lines.push(line.clone()),
            Section::Certifications => cert_lines.push(line.clone()),
            Section::Projects => project_lines.push(line.clone()),
            Section::Other => {}
        }
    }

    // 3. Name, headline, location from header
    extract_header_fields(&header_lines, source_type, &mut parsed);

    if !summary_lines.is_empty() {
        let summary = summary_lines.join(" ");
        if summary.len() >= 20 {
            parsed.scalars.push(ExtractedScalar {
                field_key: "summary".to_string(),
                value: summary,
                extraction_kind: ExtractionKind::Explicit,
                confidence: 0.85,
                needs_review: false,
            });
        }
    }

    // 4. Experiences
    parsed.experiences = parse_experiences(&experience_lines, &project_lines);

    // 5. Educations
    parsed.educations = parse_educations(&education_lines);

    // 6. Skills & Certifications
    parsed.skills = parse_skills(&skill_lines, &cert_lines);

    parsed
}

fn detect_section_heading(line: &str) -> Option<Section> {
    let cleaned = line
        .trim_matches(|c: char| !c.is_alphanumeric() && !c.is_whitespace())
        .trim()
        .to_ascii_lowercase();

    if cleaned.len() > 42 || cleaned.is_empty() {
        return None;
    }

    match cleaned.as_str() {
        "summary" | "professional summary" | "profile" | "about" | "objective" | "executive summary" => {
            Some(Section::Summary)
        }
        "experience" | "work experience" | "professional experience" | "employment" | "employment history" | "career history" => {
            Some(Section::Experience)
        }
        "education" | "academic background" | "academics" | "qualifications" => {
            Some(Section::Education)
        }
        "skills" | "technical skills" | "core competencies" | "competencies" | "top skills" | "skills & technologies" | "technologies" | "tools & technologies" => {
            Some(Section::Skills)
        }
        "certifications" | "licenses & certifications" | "certificates" | "credentials" => {
            Some(Section::Certifications)
        }
        "projects" | "key projects" | "selected projects" | "notable projects" => {
            Some(Section::Projects)
        }
        "languages" | "publications" | "awards" | "honors-awards" | "volunteer" | "interests" | "references" => {
            Some(Section::Other)
        }
        _ => None,
    }
}

fn extract_header_fields(
    header_lines: &[String],
    source_type: &SourceType,
    parsed: &mut ParsedResume,
) {
    let mut name_found = false;

    for (idx, line) in header_lines.iter().enumerate() {
        // Skip pure LinkedIn boilerplate
        let lower = line.to_ascii_lowercase();
        if lower == "contact" || lower.starts_with("page ") {
            continue;
        }

        // Check location
        if !parsed.scalars.iter().any(|s| s.field_key == "location") {
            if let Some(caps) = LOCATION_RE.captures(line) {
                if let Some(loc) = caps.get(1) {
                    parsed.scalars.push(ExtractedScalar {
                        field_key: "location".to_string(),
                        value: loc.as_str().trim().to_string(),
                        extraction_kind: ExtractionKind::Explicit,
                        confidence: 0.80,
                        needs_review: true,
                    });
                }
            }
        }

        // Likely candidate name: first clean non-contact line with 2..=4 capitalized words
        if !name_found
            && idx <= 4
            && !EMAIL_RE.is_match(line)
            && !PHONE_RE.is_match(line)
            && !LINKEDIN_RE.is_match(line)
            && !line.contains("http")
        {
            let words: Vec<&str> = line.split_whitespace().collect();
            let looks_like_name = (2..=4).contains(&words.len())
                && words.iter().all(|w| {
                    w.chars()
                        .next()
                        .map(|c| c.is_alphabetic())
                        .unwrap_or(false)
                })
                && !line.chars().any(|c| c.is_ascii_digit());
            if looks_like_name {
                parsed.scalars.push(ExtractedScalar {
                    field_key: "full_name".to_string(),
                    value: line.clone(),
                    extraction_kind: ExtractionKind::Explicit,
                    confidence: if *source_type == SourceType::LinkedinPdf {
                        0.88
                    } else {
                        0.85
                    },
                    needs_review: false,
                });
                name_found = true;
                continue;
            }
        }

        // Headline: short descriptive line right after name without email/phone
        if name_found
            && !parsed.scalars.iter().any(|s| s.field_key == "headline")
            && !EMAIL_RE.is_match(line)
            && !PHONE_RE.is_match(line)
            && !LINKEDIN_RE.is_match(line)
            && !LOCATION_RE.is_match(line)
            && line.len() >= 8
            && line.len() <= 110
        {
            parsed.scalars.push(ExtractedScalar {
                field_key: "headline".to_string(),
                value: line.clone(),
                extraction_kind: ExtractionKind::Inferred,
                confidence: 0.72,
                needs_review: true,
            });
        }
    }
}

fn parse_experiences(exp_lines: &[String], project_lines: &[String]) -> Vec<ExtractedExperience> {
    let mut results: Vec<ExtractedExperience> = Vec::new();
    let mut current: Option<ExtractedExperience> = None;

    for line in exp_lines {
        let is_bullet = line.starts_with('•')
            || line.starts_with('-')
            || line.starts_with('*')
            || line.starts_with('–')
            || line.starts_with("▪");

        if !is_bullet && DATE_RANGE_RE.is_match(line) {
            if let Some(exp) = current.take() {
                results.push(exp);
            }
            let (start_date, end_date, is_current, stripped) = extract_date_range(line);
            let (designation, organization) = split_role_and_org(&stripped);
            let inferred_industry = infer_industry(&format!("{organization} {designation}"));

            current = Some(ExtractedExperience {
                organization: if organization.is_empty() {
                    "Unspecified Organization".to_string()
                } else {
                    organization
                },
                designation: if designation.is_empty() {
                    "Unspecified Role".to_string()
                } else {
                    designation
                },
                start_date,
                end_date,
                is_current,
                industry: inferred_industry,
                responsibilities: Vec::new(),
                achievements: Vec::new(),
                projects: Vec::new(),
                extraction_kind: ExtractionKind::Explicit,
                confidence: 0.78,
                needs_review: true,
            });
            continue;
        }

        if let Some(ref mut exp) = current {
            let cleaned = line
                .trim_start_matches(['•', '-', '*', '–', '▪', ' '])
                .trim()
                .to_string();
            if cleaned.is_empty() {
                continue;
            }

            // If organization or designation was unspecified and this is a short non-bullet header line
            if !is_bullet && exp.organization == "Unspecified Organization" && cleaned.len() < 80 {
                exp.organization = cleaned;
                if exp.industry.is_none() {
                    exp.industry = infer_industry(&exp.organization);
                }
                continue;
            }

            if cleaned.to_ascii_lowercase().starts_with("project:")
                || cleaned.to_ascii_lowercase().starts_with("projects:")
            {
                exp.projects.push(cleaned);
            } else if ACHIEVEMENT_METRIC_RE.is_match(&cleaned) {
                exp.achievements.push(cleaned);
            } else {
                exp.responsibilities.push(cleaned);
            }
        }
    }

    if let Some(exp) = current {
        results.push(exp);
    }

    // Attach standalone project lines to the most recent experience if present
    if !project_lines.is_empty() {
        if let Some(first_exp) = results.first_mut() {
            for pl in project_lines.iter().take(5) {
                let cleaned = pl
                    .trim_start_matches(['•', '-', '*', '–', '▪', ' '])
                    .trim()
                    .to_string();
                if !cleaned.is_empty() {
                    first_exp.projects.push(cleaned);
                }
            }
        }
    }

    results
}

fn extract_date_range(line: &str) -> (Option<String>, Option<String>, bool, String) {
    if let Some(caps) = DATE_RANGE_RE.captures(line) {
        let full = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        let start = caps.get(1).map(|m| m.as_str().trim().to_string());
        let end_raw = caps.get(2).map(|m| m.as_str().trim().to_string());
        let is_current = end_raw
            .as_deref()
            .map(|e| {
                let l = e.to_ascii_lowercase();
                l == "present" || l == "current" || l == "now"
            })
            .unwrap_or(false);
        let end = if is_current { None } else { end_raw };
        let stripped = line
            .replace(full, "")
            .trim()
            .trim_matches(|c: char| c == '|' || c == ',' || c == '-' || c == '–' || c == '(' || c == ')')
            .trim()
            .to_string();
        (start, end, is_current, stripped)
    } else {
        (None, None, false, line.to_string())
    }
}

fn split_role_and_org(text: &str) -> (String, String) {
    for sep in [" at ", " @ ", " | ", " — ", " – ", " - ", ", "] {
        if let Some((left, right)) = text.split_once(sep) {
            let l = left.trim().to_string();
            let r = right.trim().to_string();
            if !l.is_empty() && !r.is_empty() {
                return (l, r);
            }
        }
    }
    (text.trim().to_string(), String::new())
}

fn infer_industry(context: &str) -> Option<String> {
    let lower = context.to_ascii_lowercase();
    if lower.contains("bank") || lower.contains("fintech") || lower.contains("payments") || lower.contains("capital") {
        Some("Financial Services / FinTech".to_string())
    } else if lower.contains("health") || lower.contains("med") || lower.contains("clinical") || lower.contains("pharma") {
        Some("Healthcare / Life Sciences".to_string())
    } else if lower.contains("consult") || lower.contains("advisory") {
        Some("Consulting & Advisory".to_string())
    } else if lower.contains("cloud") || lower.contains("software") || lower.contains("tech") || lower.contains("engineer") || lower.contains("saas") {
        Some("Software & Technology".to_string())
    } else {
        None
    }
}

fn parse_educations(edu_lines: &[String]) -> Vec<ExtractedEducation> {
    let mut results: Vec<ExtractedEducation> = Vec::new();
    let degree_keywords = [
        "b.tech", "b.e.", "b.sc", "b.s.", "bachelor", "m.tech", "m.sc", "m.s.", "master",
        "mba", "ph.d", "phd", "doctorate", "diploma", "b.a.", "m.a.", "associate",
    ];

    let mut i = 0;
    while i < edu_lines.len() {
        let line = &edu_lines[i];
        let lower = line.to_ascii_lowercase();
        let has_degree = degree_keywords.iter().any(|k| lower.contains(k));
        let has_institution = lower.contains("university")
            || lower.contains("institute")
            || lower.contains("college")
            || lower.contains("school")
            || lower.contains("academy");

        if has_degree || has_institution {
            let (mut start_date, mut end_date, _, stripped) = extract_date_range(line);
            if start_date.is_none() && end_date.is_none() {
                let years: Vec<String> = YEAR_RE
                    .find_iter(line)
                    .map(|m| m.as_str().to_string())
                    .collect();
                if years.len() >= 2 {
                    start_date = Some(years[0].clone());
                    end_date = Some(years[1].clone());
                } else if years.len() == 1 {
                    end_date = Some(years[0].clone());
                }
            }

            let mut institution = String::new();
            let mut qualification = String::new();
            let mut field_of_study = None;

            let (left, right) = split_role_and_org(&stripped);
            if has_degree && !right.is_empty() {
                qualification = left;
                institution = right;
            } else if has_institution && !right.is_empty() {
                institution = left;
                qualification = right;
            } else if has_institution {
                institution = stripped.clone();
                if i + 1 < edu_lines.len() {
                    let next_line = &edu_lines[i + 1];
                    let next_lower = next_line.to_ascii_lowercase();
                    if degree_keywords.iter().any(|k| next_lower.contains(k)) {
                        qualification = next_line.clone();
                        i += 1;
                    }
                }
            } else {
                qualification = stripped.clone();
                if i + 1 < edu_lines.len() {
                    institution = edu_lines[i + 1].clone();
                    i += 1;
                }
            }

            if let Some((deg, field)) = qualification.split_once(" in ") {
                let deg_clean = deg.trim().to_string();
                let field_clean = field.trim().to_string();
                if !field_clean.is_empty() {
                    qualification = deg_clean;
                    field_of_study = Some(field_clean);
                }
            }

            results.push(ExtractedEducation {
                institution: if institution.is_empty() {
                    "Unspecified Institution".to_string()
                } else {
                    institution
                },
                qualification: if qualification.is_empty() {
                    "Unspecified Qualification".to_string()
                } else {
                    qualification
                },
                field_of_study,
                start_date,
                end_date,
                extraction_kind: ExtractionKind::Explicit,
                confidence: 0.78,
                needs_review: true,
            });
        }
        i += 1;
    }

    results
}

fn parse_skills(skill_lines: &[String], cert_lines: &[String]) -> Vec<ExtractedSkill> {
    let mut results: Vec<ExtractedSkill> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for line in skill_lines {
        let mut explicit_category: Option<SkillCategory> = None;
        let payload = if let Some((prefix, rest)) = line.split_once(':') {
            let p = prefix.to_ascii_lowercase();
            if p.contains("tool") || p.contains("platform") || p.contains("cloud") {
                explicit_category = Some(SkillCategory::Tools);
            } else if p.contains("functional") || p.contains("soft") || p.contains("leadership") || p.contains("domain") {
                explicit_category = Some(SkillCategory::Functional);
            } else if p.contains("cert") {
                explicit_category = Some(SkillCategory::Certification);
            } else if p.contains("tech") || p.contains("language") || p.contains("framework") {
                explicit_category = Some(SkillCategory::Technical);
            }
            rest
        } else {
            line.as_str()
        };

        for token in payload.split([',', '|', '•', ';']) {
            let cleaned = token
                .trim()
                .trim_start_matches(['-', '*', '▪', ' '])
                .trim();
            if cleaned.len() < 2 || cleaned.len() > 55 {
                continue;
            }
            let key = cleaned.to_ascii_lowercase();
            if !seen.insert(key.clone()) {
                continue;
            }
            let (category, kind, confidence) = match &explicit_category {
                Some(cat) => (cat.clone(), ExtractionKind::Explicit, 0.88),
                None => classify_skill(&key),
            };
            results.push(ExtractedSkill {
                name: cleaned.to_string(),
                category,
                extraction_kind: kind,
                confidence,
                needs_review: confidence < 0.8,
            });
        }
    }

    for line in cert_lines {
        let cleaned = line
            .trim_start_matches(['•', '-', '*', '–', '▪', ' '])
            .trim();
        if cleaned.len() < 3 || cleaned.len() > 120 {
            continue;
        }
        let key = cleaned.to_ascii_lowercase();
        if !seen.insert(key) {
            continue;
        }
        results.push(ExtractedSkill {
            name: cleaned.to_string(),
            category: SkillCategory::Certification,
            extraction_kind: ExtractionKind::Explicit,
            confidence: 0.86,
            needs_review: false,
        });
    }

    results
}

fn classify_skill(lower: &str) -> (SkillCategory, ExtractionKind, f64) {
    if KNOWN_TOOLS.iter().any(|t| lower == *t || lower.contains(t)) {
        (SkillCategory::Tools, ExtractionKind::Inferred, 0.82)
    } else if KNOWN_FUNCTIONAL.iter().any(|f| lower == *f || lower.contains(f)) {
        (SkillCategory::Functional, ExtractionKind::Inferred, 0.80)
    } else if lower.contains("certified") || lower.contains("certification") || lower.contains("pmp") || lower.contains("aws solutions") {
        (SkillCategory::Certification, ExtractionKind::Inferred, 0.82)
    } else {
        (SkillCategory::Technical, ExtractionKind::Explicit, 0.82)
    }
}
