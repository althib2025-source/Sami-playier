/// Pure Rust high-speed SRT subtitle parser and timestamp lookup engine.

pub struct SubtitleCue {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

pub fn find_subtitle_at(srt_content: &str, position_ms: i64) -> String {
    if srt_content.trim().is_empty() || position_ms < 0 {
        return String::new();
    }

    let normalized = srt_content.replace("\r\n", "\n").replace('\r', "\n");
    for block in normalized.split("\n\n") {
        if let Some(cue) = parse_block(block) {
            if position_ms >= cue.start_ms && position_ms <= cue.end_ms {
                return cue.text;
            }
        }
    }

    String::new()
}

fn parse_block(block: &str) -> Option<SubtitleCue> {
    let lines: Vec<&str> = block
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();

    if lines.len() < 2 {
        return None;
    }

    // Locate the line containing "-->"
    let timing_idx = lines.iter().position(|l| l.contains("-->"))?;
    let timing_line = lines[timing_idx];
    let mut parts = timing_line.split("-->");
    let start_str = parts.next()?.trim();
    let end_str = parts.next()?.trim().split_whitespace().next()?;

    let start_ms = parse_timestamp(start_str)?;
    let end_ms = parse_timestamp(end_str)?;

    if timing_idx + 1 >= lines.len() {
        return None;
    }

    let text = lines[timing_idx + 1..]
        .join("\n")
        .replace("<i>", "")
        .replace("</i>", "")
        .replace("<b>", "")
        .replace("</b>", "");

    Some(SubtitleCue {
        start_ms,
        end_ms,
        text,
    })
}

fn parse_timestamp(ts: &str) -> Option<i64> {
    let cleaned = ts.replace('.', ",");
    let mut main_and_ms = cleaned.split(',');
    let hms = main_and_ms.next()?;
    let ms: i64 = main_and_ms.next().unwrap_or("0").parse().ok()?;

    let nums: Vec<i64> = hms
        .split(':')
        .filter_map(|p| p.trim().parse::<i64>().ok())
        .collect();

    if nums.len() != 3 {
        return None;
    }

    let total_ms = ((nums[0] * 3600) + (nums[1] * 60) + nums[2]) * 1000 + ms;
    Some(total_ms)
}
