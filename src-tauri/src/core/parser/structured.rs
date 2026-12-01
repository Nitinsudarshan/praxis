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

/// Matches international & domestic phone numbers (e.g. +91 95 1341 1341, +1 (415) 555-0192, 98765-43210).
static PHONE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?:\+\d{1,3}[\s\-\.]?)?(?:\(?\d{2,5}\)?[\s\-\.]?){2,4}\d{2,5}")
        .expect("valid phone regex")
});

static CONTACT_LABEL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(?:phone|mobile|mob|tel|cell|email|e-mail|mail|contact)\s*:\s*")
        .expect("valid contact label regex")
});

static EXPLICIT_LOCATION_LABEL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)^\s*(?:city|location|address|based\s+in|residence)\s*[:\-]\s*(.+)$")
        .expect("valid explicit location label regex")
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
    Regex::new(r"(?i)(\d+%|\$\d+|\d+x\b|\b\d+\+?\s*(?:hours|teams|clients|users)|\bNPS\b|\bYoY\b|\breduced\b|\bincreased\b|\bgrew\b|\bimproved\b|\bdelivered\b|\blaunched\b|\bsaved\b|\bexpanded\b)")
        .expect("valid achievement regex")
});

/// Case-sensitive location regex: only matches valid uppercase US state codes or known countries/cities.
static LOCATION_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"\b([A-Z][a-zA-Z]+(?:\s[A-Z][a-zA-Z]+)?,\s*(?:AL|AK|AZ|AR|CA|CO|CT|DE|FL|GA|HI|ID|IL|IN|IA|KS|KY|LA|ME|MD|MA|MI|MN|MS|MO|MT|NE|NV|NH|NJ|NM|NY|NC|ND|OH|OK|OR|PA|RI|SC|SD|TN|TX|UT|VT|VA|WA|WV|WI|WY|DC|India|Karnataka|Maharashtra|Tamil Nadu|Telangana|Delhi|Bengaluru|Bangalore|Mumbai|Hyderabad|Chennai|Pune|USA|United States|UK|United Kingdom|Canada|Germany|Singapore|Australia|UAE|Remote))\b",
    )
    .expect("valid location regex")
});

const KNOWN_TOOLS: &[&str] = &[
    "git", "docker", "kubernetes", "aws", "azure", "gcp", "terraform", "jira", "figma",
    "postgresql", "postgres", "mysql", "sqlite", "mongodb", "redis", "kafka", "vite",
    "webpack", "github actions", "jenkins", "linux", "tableau", "power bi", "excel",
    "vs code", "notion", "postman", "graphql", "tauri", "prisma", "supabase", "lms",
];

const KNOWN_FUNCTIONAL: &[&str] = &[
    "product management", "project management", "agile", "scrum", "stakeholder management",
    "strategy", "leadership", "mentoring", "system design", "architecture", "roadmap",
    "data analysis", "data analytics", "business analytics", "business intelligence",
    "user research", "go-to-market", "operations", "operational excellence",
    "process improvement", "budgeting", "cross-functional", "program management",
    "business analysis", "team leadership", "organizational development",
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

fn is_bullet_line(line: &str) -> bool {
    matches!(
        line.chars().next(),
        Some('•' | '●' | '○' | '▪' | '▫' | '‣' | '-' | '*' | '–' | '—')
    )
}

fn strip_bullet(line: &str) -> String {
    line.trim_start_matches(['•', '●', '○', '▪', '▫', '‣', '-', '*', '–', '—', ' '])
        .trim()
        .to_string()
}

fn extract_best_phone(text: &str) -> Option<String> {
    // Only search top 15 lines (contact header) to avoid matching numbers in body prose
    let header_scope: String = text.lines().take(15).collect::<Vec<_>>().join("\n");
    for m in PHONE_RE.find_iter(&header_scope) {
        let candidate = m.as_str().trim();
        // Skip date ranges like "2017 - 2022"
        if DATE_RANGE_RE.is_match(candidate) {
            continue;
        }
        let digit_count = candidate.chars().filter(|c| c.is_ascii_digit()).count();
        if (10..=15).contains(&digit_count) {
            return Some(candidate.to_string());
        }
    }
    None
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

    // 1. Extract explicit contact scalars
    if let Some(m) = EMAIL_RE.find(raw_text) {
        parsed.scalars.push(ExtractedScalar {
            field_key: "email".to_string(),
            value: m.as_str().to_string(),
            extraction_kind: ExtractionKind::Explicit,
            confidence: 0.96,
            needs_review: false,
        });
    }

    if let Some(phone) = extract_best_phone(raw_text) {
        parsed.scalars.push(ExtractedScalar {
            field_key: "phone".to_string(),
            value: phone,
            extraction_kind: ExtractionKind::Explicit,
            confidence: 0.92,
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

    // 3. Name, headline, location, and implicit intro summary from header
    extract_header_fields(&header_lines, source_type, &mut parsed);

    if !summary_lines.is_empty() && !parsed.scalars.iter().any(|s| s.field_key == "summary") {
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

    // 5. Educations + any certifications/credentials bundled under Education
    let (educations, bundled_certs, bundled_skills) = parse_educations_and_credentials(&education_lines);
    parsed.educations = educations;

    // 6. Skills & Certifications
    let mut all_cert_lines = cert_lines;
    all_cert_lines.extend(bundled_certs);
    let mut all_skill_lines = skill_lines;
    all_skill_lines.extend(bundled_skills);
    parsed.skills = parse_skills(&all_skill_lines, &all_cert_lines);

    parsed
}

fn detect_section_heading(line: &str) -> Option<Section> {
    if is_bullet_line(line) || DATE_RANGE_RE.is_match(line) {
        return None;
    }
    let cleaned = line
        .trim_matches(|c: char| !c.is_alphanumeric() && !c.is_whitespace())
        .trim()
        .to_ascii_lowercase();

    if cleaned.len() > 60 || cleaned.is_empty() {
        return None;
    }

    match cleaned.as_str() {
        "summary"
        | "professional summary"
        | "profile"
        | "about"
        | "objective"
        | "executive summary" => Some(Section::Summary),
        "experience"
        | "work experience"
        | "professional experience"
        | "employment"
        | "employment history"
        | "career history"
        | "relevant experience" => Some(Section::Experience),
        "education"
        | "academic background"
        | "academics"
        | "qualifications"
        | "education, certifications & credentials"
        | "education & certifications"
        | "education and certifications"
        | "education & credentials" => Some(Section::Education),
        "skills"
        | "technical skills"
        | "core competencies"
        | "competencies"
        | "top skills"
        | "skills & technologies"
        | "technologies"
        | "tools & technologies" => Some(Section::Skills),
        "certifications"
        | "licenses & certifications"
        | "certificates"
        | "credentials"
        | "certifications & credentials" => Some(Section::Certifications),
        "projects" | "key projects" | "selected projects" | "notable projects" => {
            Some(Section::Projects)
        }
        "languages"
        | "publications"
        | "awards"
        | "honors-awards"
        | "volunteer"
        | "interests"
        | "references" => Some(Section::Other),
        _ => None,
    }
}

fn strip_contact_tokens(line: &str) -> String {
    let mut s = EMAIL_RE.replace_all(line, " ").into_owned();
    s = LINKEDIN_RE.replace_all(&s, " ").into_owned();
    s = PHONE_RE.replace_all(&s, " ").into_owned();
    s = CONTACT_LABEL_RE.replace_all(&s, " ").into_owned();
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| c == '|' || c == ',' || c == '-' || c == '–' || c == '•')
        .trim()
        .to_string()
}

fn extract_header_fields(
    header_lines: &[String],
    source_type: &SourceType,
    parsed: &mut ParsedResume,
) {
    let mut name_found = false;
    let mut intro_summary_lines: Vec<String> = Vec::new();

    for (idx, line) in header_lines.iter().enumerate() {
        let lower = line.to_ascii_lowercase();
        if lower == "contact" || lower.starts_with("page ") {
            continue;
        }

        // Explicit labeled location line (e.g., "City: Bangalore", "Location: Austin, TX")
        if idx < 8 {
            if let Some(caps) = EXPLICIT_LOCATION_LABEL_RE.captures(line) {
                if let Some(loc_val) = caps.get(1) {
                    let clean_loc = loc_val
                        .as_str()
                        .split('|')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    if !clean_loc.is_empty()
                        && clean_loc.len() <= 60
                        && !parsed.scalars.iter().any(|s| s.field_key == "location")
                    {
                        parsed.scalars.push(ExtractedScalar {
                            field_key: "location".to_string(),
                            value: clean_loc,
                            extraction_kind: ExtractionKind::Explicit,
                            confidence: 0.94,
                            needs_review: false,
                        });
                    }
                    // Never treat a "City: ..." line as a headline or summary
                    continue;
                }
            }
        }

        // Only inspect top 6 header lines for unlabeled location (never body paragraphs)
        if idx < 6 && !parsed.scalars.iter().any(|s| s.field_key == "location") {
            if let Some(caps) = LOCATION_RE.captures(line) {
                if let Some(loc) = caps.get(1) {
                    parsed.scalars.push(ExtractedScalar {
                        field_key: "location".to_string(),
                        value: loc.as_str().trim().to_string(),
                        extraction_kind: ExtractionKind::Explicit,
                        confidence: 0.85,
                        needs_review: true,
                    });
                }
            }
        }

        // Name candidate: strip inline phone/email labels so "Nitin Sudarshan Phone: +91 ..." works cleanly
        if !name_found && idx <= 4 {
            let candidate = strip_contact_tokens(line)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let words: Vec<&str> = candidate.split_whitespace().collect();
            let looks_like_name = (2..=4).contains(&words.len())
                && words.iter().all(|w| {
                    w.chars()
                        .next()
                        .map(|c| c.is_uppercase())
                        .unwrap_or(false)
                })
                && !candidate.chars().any(|c| c.is_ascii_digit())
                && !candidate.contains('|');

            if looks_like_name {
                parsed.scalars.push(ExtractedScalar {
                    field_key: "full_name".to_string(),
                    value: candidate,
                    extraction_kind: ExtractionKind::Explicit,
                    confidence: if *source_type == SourceType::LinkedinPdf {
                        0.90
                    } else {
                        0.88
                    },
                    needs_review: false,
                });
                name_found = true;
                continue;
            }
        }

        // Skip pure contact lines for headline/summary
        let stripped = strip_contact_tokens(line);
        if stripped.is_empty() {
            continue;
        }

        // Headline: concise descriptor line right after name (supports pipe-separated titles up to 140 chars)
        if name_found
            && !parsed.scalars.iter().any(|s| s.field_key == "headline")
            && !line.ends_with('.')
            && stripped.len() >= 10
            && stripped.len() <= 140
        {
            parsed.scalars.push(ExtractedScalar {
                field_key: "headline".to_string(),
                value: stripped,
                extraction_kind: ExtractionKind::Inferred,
                confidence: 0.80,
                needs_review: true,
            });
            continue;
        }

        // Remaining header prose before the first section heading is the intro summary
        if name_found && stripped.len() >= 25 {
            intro_summary_lines.push(line.clone());
        }
    }

    if !intro_summary_lines.is_empty() && !parsed.scalars.iter().any(|s| s.field_key == "summary") {
        let joined = intro_summary_lines.join(" ");
        if joined.len() >= 40 {
            parsed.scalars.push(ExtractedScalar {
                field_key: "summary".to_string(),
                value: joined,
                extraction_kind: ExtractionKind::Inferred,
                confidence: 0.82,
                needs_review: true,
            });
        }
    }
}

fn parse_experiences(exp_lines: &[String], project_lines: &[String]) -> Vec<ExtractedExperience> {
    let mut results: Vec<ExtractedExperience> = Vec::new();
    let mut current: Option<ExtractedExperience> = None;

    let mut i = 0;
    while i < exp_lines.len() {
        let line = &exp_lines[i];
        let is_bullet = is_bullet_line(line);

        if !is_bullet && DATE_RANGE_RE.is_match(line) {
            if let Some(exp) = current.take() {
                results.push(exp);
            }
            let (start_date, end_date, is_current, stripped) = extract_date_range(line);
            let (mut designation, mut organization) = split_role_and_org(&stripped);
            let mut industry: Option<String> = None;

            // Check if the next line is the Organization | Domain | Industry line
            // e.g. "NavGurukul | Education & Employability | Social Impact"
            if i + 1 < exp_lines.len() {
                let next = &exp_lines[i + 1];
                if !is_bullet_line(next) && !DATE_RANGE_RE.is_match(next) && next.len() <= 120 && !next.ends_with('.') {
                    if let Some((org_part, rest_domain)) = next.split_once('|') {
                        // Line 1 was full designation (e.g. "Head - CEO's Office | Strategy, Programs & Operations")
                        // and Line 2 is "NavGurukul | Education & Employability | Social Impact"
                        designation = stripped.clone();
                        organization = org_part.trim().to_string();
                        let domain_clean = rest_domain.trim().to_string();
                        if !domain_clean.is_empty() {
                            industry = Some(domain_clean);
                        }
                        i += 1;
                    } else if organization.is_empty() && next.len() <= 70 {
                        organization = next.trim().to_string();
                        i += 1;
                    }
                }
            }

            if industry.is_none() {
                industry = infer_industry(&format!("{organization} {designation}"));
            }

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
                industry,
                responsibilities: Vec::new(),
                achievements: Vec::new(),
                projects: Vec::new(),
                extraction_kind: ExtractionKind::Explicit,
                confidence: 0.84,
                needs_review: true,
            });
            i += 1;
            continue;
        }

        if let Some(ref mut exp) = current {
            let cleaned = strip_bullet(line);
            if cleaned.is_empty() {
                i += 1;
                continue;
            }

            if cleaned.to_ascii_lowercase().starts_with("project:")
                || cleaned.to_ascii_lowercase().starts_with("projects:")
            {
                exp.projects.push(cleaned);
            } else if is_bullet {
                if ACHIEVEMENT_METRIC_RE.is_match(&cleaned) {
                    exp.achievements.push(cleaned);
                } else {
                    exp.responsibilities.push(cleaned);
                }
            } else {
                // Non-bullet narrative paragraph line under a role: merge wrapped lines cleanly
                if let Some(last) = exp.responsibilities.last_mut() {
                    if !last.ends_with('.') && last.len() < 500 {
                        last.push(' ');
                        last.push_str(&cleaned);
                    } else {
                        exp.responsibilities.push(cleaned);
                    }
                } else {
                    exp.responsibilities.push(cleaned);
                }
            }
        }
        i += 1;
    }

    if let Some(exp) = current {
        results.push(exp);
    }

    if !project_lines.is_empty() {
        if let Some(first_exp) = results.first_mut() {
            for pl in project_lines.iter().take(5) {
                let cleaned = strip_bullet(pl);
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
    if lower.contains("edtech") || lower.contains("education") || lower.contains("learning") || lower.contains("test prep") {
        Some("Education & EdTech".to_string())
    } else if lower.contains("bank") || lower.contains("fintech") || lower.contains("payments") || lower.contains("capital") {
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

fn parse_educations_and_credentials(
    edu_lines: &[String],
) -> (Vec<ExtractedEducation>, Vec<String>, Vec<String>) {
    let mut educations: Vec<ExtractedEducation> = Vec::new();
    let mut certs: Vec<String> = Vec::new();
    let mut inferred_skills: Vec<String> = Vec::new();

    let degree_keywords = [
        "b.tech", "b.e.", "b.sc", "b.s.", "bachelor", "m.tech", "m.sc", "m.s.", "master",
        "mba", "pgdm", "ph.d", "phd", "doctorate", "diploma", "b.a.", "m.a.", "associate",
    ];
    let cert_keywords = [
        "certificate", "certified", "certification", "six sigma", "black belt", "green belt",
        "specialist", "chrmp", "pmp", "google ", "cisco", "aigpe", "iim ", "johns hopkins",
        "coursera", "udemy", "aws ", "azure ",
    ];

    let mut i = 0;
    while i < edu_lines.len() {
        let line = &edu_lines[i];
        let lower = line.to_ascii_lowercase();

        if lower == "education" || lower == "certifications" || lower == "credentials" {
            i += 1;
            continue;
        }

        let has_degree = degree_keywords.iter().any(|k| lower.contains(k));
        let has_cert = cert_keywords.iter().any(|k| lower.contains(k));
        let has_institution = lower.contains("university")
            || lower.contains("institute")
            || lower.contains("college")
            || lower.contains("school")
            || lower.contains("academy");

        if has_degree {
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

            let (left, right) = split_role_and_org(&stripped);
            let mut qualification = left;
            let mut institution = right;
            let mut field_of_study = None;

            if institution.is_empty() && i + 1 < edu_lines.len() {
                let next_lower = edu_lines[i + 1].to_ascii_lowercase();
                if next_lower.contains("university")
                    || next_lower.contains("institute")
                    || next_lower.contains("college")
                {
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
            } else if let Some(open_p) = qualification.find('(') {
                if let Some(close_p) = qualification[open_p..].find(')') {
                    let inner = qualification[open_p + 1..open_p + close_p].trim();
                    if !inner.is_empty()
                        && !inner.eq_ignore_ascii_case("in progress")
                        && !inner.eq_ignore_ascii_case("pgdm")
                    {
                        field_of_study = Some(inner.to_string());
                    }
                }
            }

            educations.push(ExtractedEducation {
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
                confidence: 0.84,
                needs_review: true,
            });
        } else if has_cert {
            certs.push(line.clone());
        } else if has_institution && !line.contains(" - ") {
            // Standalone institution line with degree on next line
            let (start_date, end_date, _, stripped) = extract_date_range(line);
            let mut qualification = "Unspecified Qualification".to_string();
            if i + 1 < edu_lines.len() {
                let next_lower = edu_lines[i + 1].to_ascii_lowercase();
                if degree_keywords.iter().any(|k| next_lower.contains(k)) {
                    qualification = edu_lines[i + 1].clone();
                    i += 1;
                }
            }
            educations.push(ExtractedEducation {
                institution: stripped,
                qualification,
                field_of_study: None,
                start_date,
                end_date,
                extraction_kind: ExtractionKind::Explicit,
                confidence: 0.78,
                needs_review: true,
            });
        } else if line.contains(" - ") && line.len() <= 110 {
            // Credential line formatted as "Course / Credential - Issuer"
            certs.push(line.clone());
        } else if KNOWN_FUNCTIONAL.iter().any(|f| lower.contains(f)) && line.len() <= 90 {
            // Category heading inside credentials (e.g. "Operational Excellence", "Data Analytics, Business Analytics, and Business Intelligence")
            inferred_skills.push(format!("Functional: {}", line.replace(" and ", ", ")));
        }
        i += 1;
    }

    (educations, certs, inferred_skills)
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
            } else if p.contains("functional")
                || p.contains("soft")
                || p.contains("leadership")
                || p.contains("domain")
            {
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

        for token in payload.split([',', '|', '•', '●', ';']) {
            let cleaned = strip_bullet(token);
            if cleaned.len() < 2 || cleaned.len() > 60 {
                continue;
            }
            let key = cleaned.to_ascii_lowercase();
            if !seen.insert(key.clone()) {
                continue;
            }
            let (category, kind, confidence) = match &explicit_category {
                Some(cat) => (cat.clone(), ExtractionKind::Explicit, 0.86),
                None => classify_skill(&key),
            };
            results.push(ExtractedSkill {
                name: cleaned,
                category,
                extraction_kind: kind,
                confidence,
                needs_review: confidence < 0.8,
            });
        }
    }

    for line in cert_lines {
        let cleaned = strip_bullet(line);
        if cleaned.len() < 3 || cleaned.len() > 140 {
            continue;
        }
        let key = cleaned.to_ascii_lowercase();
        if !seen.insert(key) {
            continue;
        }
        results.push(ExtractedSkill {
            name: cleaned,
            category: SkillCategory::Certification,
            extraction_kind: ExtractionKind::Explicit,
            confidence: 0.88,
            needs_review: false,
        });
    }

    results
}

fn classify_skill(lower: &str) -> (SkillCategory, ExtractionKind, f64) {
    if KNOWN_TOOLS.iter().any(|t| lower == *t || lower.contains(t)) {
        (SkillCategory::Tools, ExtractionKind::Inferred, 0.82)
    } else if KNOWN_FUNCTIONAL
        .iter()
        .any(|f| lower == *f || lower.contains(f))
    {
        (SkillCategory::Functional, ExtractionKind::Inferred, 0.80)
    } else if lower.contains("certified")
        || lower.contains("certification")
        || lower.contains("pmp")
        || lower.contains("aws solutions")
    {
        (SkillCategory::Certification, ExtractionKind::Inferred, 0.82)
    } else {
        (SkillCategory::Technical, ExtractionKind::Explicit, 0.82)
    }
}
