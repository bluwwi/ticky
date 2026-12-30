//! 65% and full-size ANSI keyboard previews. Horizontal positions are in key widths.
use crate::KeyInfo;

pub fn layout(full_size: bool) -> Vec<KeyInfo> {
    let mut keys = Vec::with_capacity(if full_size { 104 } else { 68 });
    let mut row = |mut left: f32, top: i32, entries: &[(i32, &str, &str)]| {
        for &(code, legend, upper) in entries {
            let span = match code {
                8 | 96 => 2.,
                9 | 220 => 1.5,
                20 => 1.75,
                161 if !full_size => 1.75,
                161 => 2.75,
                93 | 163 | 165 if !full_size => 1.,
                13 | 160 => 2.25,
                32 => 6.25,
                91..=93 | 162..=165 => 1.25,
                _ => 1.,
            };
            keys.push(KeyInfo {
                code,
                held: false,
                legend: legend.into(),
                upper: upper.into(),
                left,
                top,
                span,
                rows: if matches!(code, 107 | 269) { 2 } else { 1 },
            });
            left += span;
        }
    };

    if full_size {
        // Group the function keys in fours without widening their caps.
        row(0., 0, &[(27, "Esc", "")]);
        row(
            2.,
            0,
            &[
                (112, "F1", ""),
                (113, "F2", ""),
                (114, "F3", ""),
                (115, "F4", ""),
            ],
        );
        row(
            6.5,
            0,
            &[
                (116, "F5", ""),
                (117, "F6", ""),
                (118, "F7", ""),
                (119, "F8", ""),
            ],
        );
        row(
            11.,
            0,
            &[
                (120, "F9", ""),
                (121, "F10", ""),
                (122, "F11", ""),
                (123, "F12", ""),
            ],
        );
    }
    let first = i32::from(full_size);
    row(
        0.,
        first,
        &[
            if full_size {
                (192, "`", "~")
            } else {
                (27, "Esc", "")
            },
            (49, "1", "!"),
            (50, "2", "@"),
            (51, "3", "#"),
            (52, "4", "$"),
            (53, "5", "%"),
            (54, "6", "^"),
            (55, "7", "&"),
            (56, "8", "*"),
            (57, "9", "("),
            (48, "0", ")"),
            (189, "-", "_"),
            (187, "=", "+"),
            (8, "Backspace", ""),
        ],
    );
    row(
        0.,
        first + 1,
        &[
            (9, "Tab", ""),
            (81, "Q", ""),
            (87, "W", ""),
            (69, "E", ""),
            (82, "R", ""),
            (84, "T", ""),
            (89, "Y", ""),
            (85, "U", ""),
            (73, "I", ""),
            (79, "O", ""),
            (80, "P", ""),
            (219, "[", "{"),
            (221, "]", "}"),
            (220, "\\", "|"),
        ],
    );
    row(
        0.,
        first + 2,
        &[
            (20, "Caps", ""),
            (65, "A", ""),
            (83, "S", ""),
            (68, "D", ""),
            (70, "F", ""),
            (71, "G", ""),
            (72, "H", ""),
            (74, "J", ""),
            (75, "K", ""),
            (76, "L", ""),
            (186, ";", ":"),
            (222, "'", "\""),
            (13, "Enter", ""),
        ],
    );
    row(
        0.,
        first + 3,
        &[
            (160, "Shift", ""),
            (90, "Z", ""),
            (88, "X", ""),
            (67, "C", ""),
            (86, "V", ""),
            (66, "B", ""),
            (78, "N", ""),
            (77, "M", ""),
            (188, ",", "<"),
            (190, ".", ">"),
            (191, "/", "?"),
            (161, "Shift", ""),
        ],
    );
    row(
        0.,
        first + 4,
        &[
            (162, "Ctrl", ""),
            (91, "Win", ""),
            (164, "Alt", ""),
            (32, "Space", ""),
            (165, "Alt", ""),
        ],
    );
    if !full_size {
        // Fn uses the Menu key sample, as in the web preview.
        row(
            11.,
            4,
            &[
                (93, "Fn", ""),
                (163, "Ctrl", ""),
                (37, "←", ""),
                (40, "↓", ""),
                (39, "→", ""),
            ],
        );
        row(15., 0, &[(46, "Del", "")]);
        row(15., 1, &[(33, "PgUp", "")]);
        row(15., 2, &[(34, "PgDn", "")]);
        row(14., 3, &[(38, "↑", ""), (35, "End", "")]);
        keys.sort_by(|a, b| a.top.cmp(&b.top).then_with(|| a.left.total_cmp(&b.left)));
        return keys;
    }
    row(
        11.25,
        5,
        &[(92, "Win", ""), (93, "Menu", ""), (163, "Ctrl", "")],
    );

    // Navigation cluster and inverted-T arrows.
    row(
        15.,
        0,
        &[(44, "PrtSc", ""), (145, "ScrLk", ""), (19, "Pause", "")],
    );
    row(
        15.,
        1,
        &[(45, "Ins", ""), (36, "Home", ""), (33, "PgUp", "")],
    );
    row(
        15.,
        2,
        &[(46, "Del", ""), (35, "End", ""), (34, "PgDn", "")],
    );
    row(16., 4, &[(38, "↑", "")]);
    row(15., 5, &[(37, "←", ""), (40, "↓", ""), (39, "→", "")]);

    // Windows reports an extended Enter separately from the main Enter.
    row(
        18.,
        1,
        &[
            (144, "Num", ""),
            (111, "/", ""),
            (106, "*", ""),
            (109, "-", ""),
        ],
    );
    row(
        18.,
        2,
        &[
            (103, "7", ""),
            (104, "8", ""),
            (105, "9", ""),
            (107, "+", ""),
        ],
    );
    row(18., 3, &[(100, "4", ""), (101, "5", ""), (102, "6", "")]);
    row(
        18.,
        4,
        &[
            (97, "1", ""),
            (98, "2", ""),
            (99, "3", ""),
            (269, "Enter", ""),
        ],
    );
    row(18., 5, &[(96, "0", ""), (110, ".", "")]);
    keys
}

#[test]
fn full_size_keys_fit_without_overlap() {
    let keys = layout(true);
    assert_eq!(keys.len(), 104);
    let mut occupied = [[false; 22 * 4]; 6];
    for key in keys {
        if matches!(key.code, 48..=57 | 65..=90 | 112..=123) {
            assert_eq!((key.span, key.rows), (1., 1), "{}", key.legend);
        }
        for y in key.top..key.top + key.rows {
            for x in (key.left * 4.) as usize..((key.left + key.span) * 4.) as usize {
                let cell = &mut occupied[y as usize][x];
                assert!(!*cell, "overlapping key {}", key.legend);
                *cell = true;
            }
        }
    }
    // Keep the typing rows, navigation block and numpad flush with each other.
    for row in &occupied[1..] {
        assert!(row[..15 * 4].iter().all(|&cell| cell));
        assert!(row[18 * 4..].iter().all(|&cell| cell));
    }
    assert!(occupied[1..=2].iter().flatten().all(|&cell| cell));
}

#[test]
fn compact_keys_fill_five_rows_and_keep_physical_sound_codes() {
    let keys = layout(false);
    let full = layout(true);
    assert_eq!(keys.len(), 68);
    let mut codes = std::collections::HashSet::new();
    let mut widths = [0.; 5];
    for key in keys {
        assert!(codes.insert(key.code));
        assert!(full.iter().any(|k| k.code == key.code));
        let width = &mut widths[key.top as usize];
        assert_eq!(key.left, *width);
        assert_eq!(key.rows, 1);
        *width += key.span;
    }
    assert_eq!(widths, [16.; 5]);
}
