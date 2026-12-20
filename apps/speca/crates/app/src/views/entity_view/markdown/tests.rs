use super::*;

#[test]
fn inline_marks_use_displayed_utf8_byte_ranges_and_preserve_unmatched_markers() {
    let (text, marks) = inline("Pay **€42** with `café**` and **unfinished");
    assert_eq!(text, "Pay €42 with café** and **unfinished");
    assert_eq!(marks[0].1, Mark::Strong);
    assert_eq!(&text[marks[0].0.clone()], "€42");
    assert_eq!(marks[1].1, Mark::Code);
    assert_eq!(&text[marks[1].0.clone()], "café**");
}

#[test]
fn edits_preserve_unselected_markup_and_utf8_offsets() {
    let source = "## Café\n\n+ Pay **€42** with `card`.";
    let mut doc = Document::new(source, Theme::dark());
    let text = std::mem::take(&mut doc.text);
    assert_eq!(text, "Café\n\n•  Pay €42 with card.");
    assert_eq!(&text[doc.highlights[0].0.clone()], "Café");
    assert_eq!(&text[doc.fonts[0].0.clone()], "card");
    let start = text.find('€').unwrap();
    let end = start + "€42".len();
    let (source, pos) = doc.replace(start..end, "£50");
    assert_eq!(source, "## Café\n\n+ Pay **£50** with `card`.");
    assert_eq!(pos, start + "£50".len());
    assert_eq!(
        doc.replace(end..end, "!").0,
        "## Café\n\n+ Pay **€42**! with `card`."
    );
    assert_eq!(
        doc.replace(0..text.len(), "# New\n- **item**"),
        ("# New\n- **item**".into(), "New\n•  item".len())
    );
}

#[test]
fn typing_completes_markup_and_keeps_adjacent_input_outside_it() {
    let mut raw = String::new();
    let mut pos = 0;
    for ch in "# Pay **now**.\n- `café`!".chars() {
        let doc = Document::new(&raw, Theme::light());
        (raw, pos) = doc.replace(pos..pos, &ch.to_string());
    }
    assert_eq!(raw, "# Pay **now**.\n- `café`!");
    assert_eq!(pos, "Pay now.\n•  café!".len());
}

#[test]
fn deletion_across_spans_keeps_delimiters_balanced() {
    let doc = Document::new("Pay **today** or `later`", Theme::light());
    assert_eq!(doc.replace(4..9, "").0, "Pay  or `later`");
    assert_eq!(doc.replace(6..15, "/").0, "Pay **to**/`ter`");
}
