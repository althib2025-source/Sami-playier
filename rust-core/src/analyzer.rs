/// Pure Rust binary header analyzer for video containers and stream metadata.
/// Inspects magic bytes and container boxes (MP4/MOV ftyp, Matroska/WebM EBML, AVI RIFF, FLV, MPEG-TS, OGG).

pub fn analyze_video_bytes(data: &[u8], file_name: &str) -> String {
    if data.is_empty() {
        return format!(
            "اسم الملف: {}\nالحالة: لم يتم قراءة بيانات من الملف.",
            file_name
        );
    }

    let (container, codec_hint, details) = detect_container(data);
    let hex_preview: String = data
        .iter()
        .take(12)
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ");

    format!(
        "اسم الملف: {}\nالحاوية (Container): {}\nتقدير الترميز: {}\nتفاصيل التحليل: {}\nتوقيع البايتات الأولى: {}...",
        file_name, container, codec_hint, details, hex_preview
    )
}

fn detect_container(data: &[u8]) -> (&'static str, &'static str, String) {
    // MP4 / MOV / M4V / 3GP (ISO Base Media File Format: bytes 4..8 == "ftyp")
    if data.len() >= 12 && &data[4..8] == b"ftyp" {
        let brand = String::from_utf8_lossy(&data[8..12]).to_string();
        let codec_hint = detect_mp4_codecs(data);
        let format_label = match brand.as_str() {
            "qt  " => "QuickTime Movie (MOV)",
            "3gp4" | "3gp5" | "3gp6" => "3GPP Mobile Video (3GP)",
            "M4V " => "MPEG-4 Video (M4V)",
            _ => "MPEG-4 Part 14 (MP4)",
        };
        return (
            format_label,
            codec_hint,
            format!("العلامة الرئيسية (Major Brand): '{}'", brand.trim()),
        );
    }

    // Matroska (MKV) or WebM (EBML header: 1A 45 DF A3)
    if data.len() >= 4 && data[0..4] == [0x1A, 0x45, 0xDF, 0xA3] {
        let is_webm = find_ascii(data, b"webm");
        let is_matroska = find_ascii(data, b"matroska");
        if is_webm {
            return (
                "WebM (EBML)",
                "VP8 / VP9 / AV1 + Opus/Vorbis",
                "تم رصد ترويسة EBML مخصصة لملفات WebM عالية الكفاءة.".to_string(),
            );
        } else if is_matroska {
            return (
                "Matroska Video (MKV)",
                "H.264 / H.265 (HEVC) / AV1",
                "حاوية MKV مرنة تدعم تعدد المسارات الصوتية والترجمات.".to_string(),
            );
        }
        return (
            "EBML Media Container (MKV/WebM)",
            "متعدد الترميزات",
            "تم التعرف على توقيع EBML القياسي.".to_string(),
        );
    }

    // AVI (RIFF .... AVI )
    if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"AVI " {
        return (
            "Audio Video Interleave (AVI)",
            "MPEG-4 ASP / DivX / Xvid / H.264",
            "حاوية RIFF AVI كلاسيكية.".to_string(),
        );
    }

    // FLV (FLV)
    if data.len() >= 4 && &data[0..3] == b"FLV" {
        return (
            "Flash Video (FLV)",
            "H.264 / Sorenson Spark / VP6",
            format!("إصدار FLV رقم {}", data[3]),
        );
    }

    // OGG / OGV (OggS)
    if data.len() >= 4 && &data[0..4] == b"OggS" {
        return (
            "Ogg Media (OGV/OGG)",
            "Theora / Opus / Vorbis",
            "تم رصد ترويسة OggS القياسية.".to_string(),
        );
    }

    // MPEG-TS (Sync byte 0x47 every 188 bytes)
    if data.len() >= 377 && data[0] == 0x47 && data[188] == 0x47 && data[376] == 0x47 {
        return (
            "MPEG Transport Stream (TS)",
            "H.264 / MPEG-2 / H.265",
            "بث حزم بطول قياسي 188 بايت.".to_string(),
        );
    }

    (
        "صيغة فيديو عامة / غير قياسية",
        "يتم التحقق عبر محرك فك التشفير المدمج",
        "لم يطابق التوقيع الثنائي الصيغ الشائعة، سيتولى المشغل قراءة المسار مباشرة.".to_string(),
    )
}

fn detect_mp4_codecs(data: &[u8]) -> &'static str {
    if find_ascii(data, b"av01") {
        "AV1 (ترميز حديث عالي الكفاءة)"
    } else if find_ascii(data, b"hvc1") || find_ascii(data, b"hev1") {
        "H.265 / HEVC"
    } else if find_ascii(data, b"avc1") {
        "H.264 / AVC"
    } else if find_ascii(data, b"vp09") {
        "VP9"
    } else {
        "H.264 / HEVC / AAC (قياسي)"
    }
}

fn find_ascii(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}
