use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use foldhash::HashMap;

use crate::components::{Page, Section};

static CSS_PROPERTIES: GlobalSignal<Vec<PropGroup>> = Signal::global(|| {
    let now = std::time::Instant::now();

    // Load a hashmap of popularity data
    // Source: https://chromestatus.com/data/csspopularity
    let raw_css_popularity: &str = include_str!("../../data/css-popularity.json");
    let css_popularity: Vec<PropPopularity> = serde_json::from_str(raw_css_popularity).unwrap();
    let css_popularity: HashMap<String, f64> = css_popularity
        .into_iter()
        .map(|prop| (prop.property_name, prop.day_percentage))
        .collect();

    // Load crate data
    let raw_css_prop_groups: &str = include_str!("../../data/css-property-groups.json");
    let mut css_prop_groups: Vec<PropGroup> = serde_json::from_str(raw_css_prop_groups).unwrap();

    // Fill in percentages for each entry
    for group in &mut css_prop_groups {
        for entry in &mut group.entries {
            entry.percentage = match &entry.properties {
                Some(props) => *props
                    .iter()
                    .filter_map(|prop_name| css_popularity.get(prop_name))
                    .max_by(|a, b| a.total_cmp(b))
                    .unwrap_or(&0.0),
                None => *css_popularity.get(&entry.name).unwrap_or(&0.0),
            }
        }
    }

    println!("{}ms", now.elapsed().as_millis());

    css_prop_groups
});

#[component]
pub fn StatusTabs(current_tab: &'static str) -> Element {
    struct Tab {
        href: &'static str,
        label: &'static str,
    }
    const TABS: &[Tab] = &[
        Tab {
            href: "/status/css",
            label: "CSS Properties",
        },
        Tab {
            href: "/status/elements",
            label: "HTML Elements",
        },
        Tab {
            href: "/status/events",
            label: "Events",
        },
        Tab {
            href: "/status/wpt",
            label: "WPT Tests",
        },
        Tab {
            href: "/status/wpt/history",
            label: "WPT History",
        },
    ];

    rsx!(
        div {
            style: "margin-top: 48px",
            class: "tab-container",
            for tab in TABS {
                a {
                    class: if tab.href.ends_with(current_tab) {
                        "tab tab--selected"
                    } else {
                        "tab"
                    },
                    href: tab.href,
                    {tab.label}
                }
            }
        }
    )
}

#[component]
pub fn StatusHeader() -> Element {
    rsx!(
        h1 { "Status" }
        p {
            class: "introduction",
            dangerous_inner_html: r#"
                This page documents the implementation status of various HTML and CSS features in Blitz.
            "#,
        }
    )
}

#[component]
pub fn CssSupportPage() -> Element {
    rsx! {
        Page { title: "Status: CSS".into(),
            StatusHeader {}
            StatusTabs { current_tab: "css" }
            p {
                class: "introduction introduction--small",
                dangerous_inner_html: r#"
                    CSS Properties are grouped into logical feature grouping, and  within each group they are roughly ordered by the percentage of web pages 
                    that use that property. You can generally assume that if the longhand versions of a property are supported then the shorthand version will also be supported and vice-versa.
                "#,
            }
            for group in CSS_PROPERTIES() {
                Section {
                    section_key: group.id.clone(),
                    heading: group.name,
                    description: group.notes,
                    SupportTable { entries: group.entries, use_column: true }
                }
            }
        }
    }
}

static HTML_EVENTS: GlobalSignal<Vec<PropGroup>> = Signal::global(|| {
    // Load crate data
    let raw_html_event_groups: &str = include_str!("../../data/html-event-groups.json");
    serde_json5::from_str(raw_html_event_groups).unwrap()
});

#[component]
pub fn EventSupportPage() -> Element {
    rsx! {
        Page { title: "Status: Events".into(),
            StatusHeader {}
            StatusTabs { current_tab: "events" }
            for group in HTML_EVENTS() {
                Section {
                    section_key: group.id.clone(),
                    heading: group.name,
                    description: group.notes,
                    SupportTable { entries: group.entries, use_column: false, name_column: "Event / API" }
                }
            }
        }
    }
}

static HTML_ELEMENTS: GlobalSignal<Vec<PropGroup>> = Signal::global(|| {
    // Load crate data
    let raw_html_event_groups: &str = include_str!("../../data/html-element-groups.json");
    serde_json5::from_str(raw_html_event_groups).unwrap()
});

#[component]
pub fn ElementSupportPage() -> Element {
    rsx! {
        Page { title: "Status: Elements".into(),
            StatusHeader {}
            StatusTabs { current_tab: "elements" }
            for group in HTML_ELEMENTS() {
                Section {
                    section_key: group.id.clone(),
                    heading: group.name,
                    description: group.notes,
                    SupportTable { entries: group.entries, use_column: false }
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropPopularity {
    pub property_name: String,
    pub day_percentage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropGroup {
    pub id: String,
    pub name: String,
    pub notes: Option<String>,
    pub entries: Vec<PropEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropEntry {
    pub name: String,
    pub status: Option<PropStatus>,
    #[serde(default)]
    pub issues: Vec<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub percentage: f64,
    pub properties: Option<Vec<String>>,
    pub values: Option<Vec<PropValue>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PropStatus {
    Yes,
    No,
    Partial,
    InProgress,
}

impl PropStatus {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Yes => "✅ Supported",
            Self::No => "❌ Not supported",
            Self::Partial => "⚠️ Partial support",
            Self::InProgress => "🚧 In Progress",
        }
    }
}

impl PropStatus {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Yes => "css-prop--supported",
            Self::No => "css-prop--not-supported",
            Self::Partial => "css-prop--partial-support",
            Self::InProgress => "css-prop--in-progress",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropValue {
    pub value: String,
    pub status: PropStatus,
    #[serde(default)]
    pub issues: Vec<String>,
    pub notes: Option<String>,
}

#[component]
pub fn SupportTable(
    entries: Vec<PropEntry>,
    use_column: bool,
    #[props(default = "Property")] name_column: &'static str,
) -> Element {
    rsx! {
        table {
            class: "full-width fixed-layout",
            style: "background: transparent",
            thead {
                tr {
                    if use_column {
                        th { style: "color: #666;text-align: right;width: 60px", "% use" }
                    }
                    th { style: "color: #666", class: "use-case-column", {name_column} }
                    th { style: "color: #666", "Status" }
                }
            }
            tbody { style: "background: transparent",
                for entry in entries {
                    SupportTableRow { entry, use_column }
                }
            }
        }
    }
}

#[component]
fn SupportTableRow(entry: PropEntry, use_column: bool) -> Element {
    rsx! {
        tr { class: if entry.values.is_none() { entry.status.map(|status| status.class()).unwrap_or("") } else { "css-prop--split-by-value" },
            if use_column {
                td { style: "vertical-align: top;color: #666;text-align: right",
                    {format!("{:.0}%", entry.percentage * 100.0)}
                }
            }
            td { style: "vertical-align: top;font-weight: bold;", {entry.name.clone()} }
            td {
                if let Some(status) = entry.status {
                    {status.icon()}
                }
                for issue in entry.issues {
                    span {
                        " "
                        IssueLink { issue }
                    }
                }
                if let Some(values) = &entry.values {
                    table { style: "border: 0;width: 100%;background: transparent",
                        tbody { style: "background: transparent",
                            for value in values {
                                PropValueItem {
                                    prop: entry.name.clone(),
                                    value: value.clone(),
                                }
                            }
                        }
                    }
                }
                if let Some(notes) = entry.notes {
                    p {
                        style: "margin: 0;color: #333;font-size: 0.8em;margin-top: 3px;",
                        style: if entry.values.is_some() { "margin: 0;color: #333;font-size: 0.8em;margin-top: 6px;" },
                        dangerous_inner_html: notes,
                    }
                }
            }
        }
    }
}

#[component]
fn PropValueItem(prop: String, value: PropValue) -> Element {
    rsx!(
        tr { class: value.status.class(),
            td { style: "vertical-align:top;border: 0;width: 40%", {value.value} }
            td { style: "border: 0;",
                {value.status.icon()}
                for issue in value.issues {
                    span {
                        " "
                        IssueLink { issue }
                    }
                }
                if let Some(notes) = value.notes {
                    p {
                        style: "margin: 2px 0;color: #333;font-size: 0.8em",
                        dangerous_inner_html: notes,
                    }
                }
            }
        }
    )
}

#[component]
fn IssueLink(issue: String) -> Element {
    let (repo, num) = issue.rsplit_once('#').unwrap();
    let (org, repo) = repo.rsplit_once('/').unwrap();
    rsx!(
        a {
            href: "https://github.com/{org}/{repo}/issues/{num}",
            target: "_blank",
            "{repo}#{num}"
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render_component;

    #[test]
    fn event_status_renders_observers_and_separates_lifecycle_from_resources() {
        let (html, _) = render_component(EventSupportPage, ());
        let section = |heading| {
            let (_, start) = html.split_once(&format!("<h3>{heading}</h3>")).unwrap();
            start.split_once("</section>").unwrap().0
        };

        assert!(html.contains(">Event / API</th>"));
        assert!(!html.contains(">Property</th>"));
        assert!(section("Observer APIs").contains(">ResizeObserver</td>"));
        let resources = section("Resource Loading");
        for name in ["load", "error", "abort"] {
            assert!(resources.contains(&format!(">{name}</td>")));
        }
        assert!(!resources.contains(">unload</td>"));

        let lifecycle = section("Document / Page Lifecycle");
        assert!(lifecycle.contains("Target: Window"));
        for name in [
            "DOMContentLoaded",
            "load",
            "unload",
            "beforeunload",
            "pageshow",
            "pagehide",
            "visibilitychange",
            "readystatechange",
        ] {
            assert!(lifecycle.contains(&format!(">{name}</td>")));
        }

        let global = section("Window / Global");
        assert!(global.contains(">resize</td>"));
        assert!(!global.contains(">load</td>"));
        assert!(!global.contains(">DOMContentLoaded</td>"));
    }

    #[test]
    fn support_table_defaults_to_property_header() {
        let (html, _) = render_component(CssSupportPage, ());
        assert!(html.contains(">Property</th>"));
        assert!(!html.contains(">Event / API</th>"));
    }
}
