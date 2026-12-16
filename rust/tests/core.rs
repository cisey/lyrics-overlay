use lyrics_overlay_core::{lyrics::*, matching::*, playback::*};
use proptest::prelude::*;

#[test]
fn turkish_and_titles() {
    assert_eq!(
        norm_tokens("Işıklar İçinde Café"),
        ["isiklar", "icinde", "cafe"]
    );
    assert_eq!(
        norm_tokens("Şarkı Sözleri 2026"),
        ["sarki", "sozleri", "2026"]
    );
    for (input, expected) in [
        (
            "Macklemore - Can't Hold Us (feat. Ray Dalton) [Official Video]",
            "Macklemore - Can't Hold Us",
        ),
        ("Artist - Song | Official Video", "Artist - Song"),
        (
            "Cool Music Channel | Artist - Song Title",
            "Artist - Song Title",
        ),
        ("Official Audio | Midnight Sky", "Midnight Sky"),
        (
            "Duman - Senden Daha Güzel (Resmi Klip) Şarkı Sözleri",
            "Duman - Senden Daha Güzel",
        ),
    ] {
        assert_eq!(clean_title(input), expected);
    }
    let pairs = guess_pairs(
        "Daft Punk - Instant Crush (Official Video)",
        "Daft PunkVEVO",
    );
    assert!(pairs.contains(&("Daft Punk".into(), "Instant Crush".into())));
    assert!(make_queries(&pairs).len() <= 6);
    let title = norm_tokens("To Glory");
    assert!(title_score(&title, "To Glory") > title_score(&title, "The Road to Glory"));
    let artist = norm_tokens("Daft Punk");
    assert!(artist_ok(&artist, "Daft Punk", "Instant Crush"));
    assert!(!artist_ok(&artist, "Coldplay", "Yellow"));
    let title = norm_tokens("Instant Crush");
    assert!(
        pair_sim(&artist, &title, "Instant Crush", "Daft Punk")
            > pair_sim(&artist, &title, "Instant Crush", "Other Artist")
    );
}

fn assert_lines(lines: Vec<Line>, times: &[f64], texts: &[&str]) {
    assert_eq!(lines.iter().map(|l| l.time).collect::<Vec<_>>(), times);
    assert_eq!(
        lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(),
        texts
    );
}

#[test]
fn lrc_multitag_and_offsets() {
    assert_lines(
        parse_lrc("[00:10.00]Line two\n[00:05.00][00:20.00]Chorus\n[00:01.00]Producer: Someone"),
        &[5.0, 10.0, 20.0],
        &["Chorus", "Line two", "Chorus"],
    );
    assert_lines(
        parse_lrc("[offset:+500]\n[00:00.20]Too early\n[00:02.00]Second"),
        &[0.0, 1.5],
        &["Too early", "Second"],
    );
    assert_lines(
        parse_lrc("[offset:-500]\n[00:01.00]Delayed"),
        &[1.5],
        &["Delayed"],
    );
    assert_lines(
        parse_lrc("[OFFSET: 500]\n[00:03.00]Shifted\n[00:00.50]作词：张三"),
        &[2.5],
        &["Shifted"],
    );
}

#[test]
fn json_and_plain_fallback() {
    let input = r#"[{"text":"Written by: Test","time":{"total":1.0}},{"text":"Broken","time":{}},{"text":"Second line","time":{"total":12.5}},{"text":"First line","time":{"total":5.0}}]"#;
    assert_lines(
        parse_synced(input),
        &[5.0, 12.5],
        &["First line", "Second line"],
    );
    assert_lines(parse_synced("[00:04.00]Plain LRC"), &[4.0], &["Plain LRC"]);
    assert_eq!(
        clean_plain(" \n[ar:Example]\n First \nSecond"),
        ["First", "Second"]
    );
    assert_eq!(estimate_times(3, 0.0), [0.0, 4.0, 8.0]);
    assert_eq!(estimate_times(0, 200.0), Vec::<f64>::new());
}

#[test]
fn playback_boundaries() {
    let times = [10.0, 20.0, 30.0];
    for (time, scroll, expected) in [
        (5.0, 0, -1),
        (5.0, -5, -1),
        (15.0, 0, 0),
        (25.0, 10, 2),
        (35.0, -1, 1),
        (20.0, 0, 1),
    ] {
        assert_eq!(clamped_index(&times, time, scroll), expected);
    }
    assert_eq!(clamped_index(&[], 0.0, 1), -1);
    assert_eq!(clamped_index(&times, 20.0, isize::MAX), 2);
    assert_eq!(song_clock(20.0, 2.5, true), 22.5);
    assert_eq!(song_clock(20.0, 2.5, false), 20.0);
}

proptest! {
    #[test]
    fn arbitrary_lrc_is_sorted_and_finite(input in any::<String>()) {
        let lines = parse_lrc(&input);
        prop_assert!(lines.iter().all(|l| l.time.is_finite() && l.time >= 0.0));
        prop_assert!(lines.windows(2).all(|p| p[0].time <= p[1].time));
    }
    #[test]
    fn index_stays_in_bounds(mut times in prop::collection::vec(0.0f64..1000.0, 0..100), position in -100.0f64..1200.0, scroll in -200isize..200) {
        times.sort_by(f64::total_cmp);
        let idx = clamped_index(&times, position, scroll);
        prop_assert!(idx >= -1 && idx < times.len() as isize);
    }
}
