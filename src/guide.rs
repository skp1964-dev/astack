pub const GUIDE: &str = include_str!("../docs/GUIDE.md");

/// Command topics, taken from `## astack <topic>` headings.
pub fn topics() -> Vec<&'static str> {
    GUIDE
        .lines()
        .filter_map(|line| line.strip_prefix("## astack "))
        .map(|rest| rest.split_whitespace().next().unwrap_or(rest))
        .collect()
}

/// One command section, from its heading to the next `## ` heading.
pub fn section(topic: &str) -> Option<&'static str> {
    let topic = topic.trim();
    let topic = topic.strip_prefix("astack ").unwrap_or(topic).trim();
    let needle = format!("## astack {topic}");

    let mut start = None;
    let mut end = GUIDE.len();
    let mut pos = 0;

    for line in GUIDE.split_inclusive('\n') {
        let trimmed = line.trim_end();
        if start.is_none() {
            if trimmed == needle {
                start = Some(pos);
            }
        } else if trimmed.starts_with("## ") {
            end = pos;
            break;
        }
        pos += line.len();
    }

    start.map(|start| GUIDE[start..end].trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_section() {
        for topic in topics() {
            assert!(section(topic).is_some(), "missing section for {topic}");
        }
    }

    #[test]
    fn section_accepts_the_astack_prefix() {
        assert_eq!(section("index"), section("astack index"));
    }

    #[test]
    fn section_stops_at_the_next_heading() {
        let section = section("status").expect("status section");
        assert!(section.contains("astack status"));
        assert!(!section.contains("## astack index"));
    }
}
