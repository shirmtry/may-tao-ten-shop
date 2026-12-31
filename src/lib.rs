#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

pub const CATEGORIES: [(&str, [&str; 8]); 8] = [
    (
        "Thời trang",
        ["Nhà Xinh", "Mây", "Lụa", "Gió", "Nắng", "Vải", "Kim", "Áo"],
    ),
    (
        "Đồ ăn",
        [
            "Bếp Nhỏ",
            "Măm",
            "Cơm",
            "Bánh",
            "Trà",
            "Cà Phê",
            "Ngon",
            "Nóng",
        ],
    ),
    (
        "Mỹ phẩm",
        [
            "Da Mềm", "Hoa", "Sương", "Sen", "Glow", "Mịn", "Tinh", "Nắng",
        ],
    ),
    (
        "Handmade",
        [
            "Tỉ Mỉ",
            "Gỗ",
            "Len",
            "Đất",
            "Thủ Công",
            "Mộc",
            "Khéo",
            "Xinh",
        ],
    ),
    (
        "Thú cưng",
        ["Mochi", "Bông", "Cún", "Mèo", "Paw", "Miu", "Bụi", "Tròn"],
    ),
    (
        "Công nghệ",
        [
            "Tech", "Smart", "Byte", "Pixel", "Nhanh", "Gọn", "Hub", "Lab",
        ],
    ),
    (
        "Nhà cửa",
        ["Tổ Ấm", "Gỗ", "Nhà", "An", "Nệm", "Đèn", "Mộc", "Gọn"],
    ),
    (
        "Quà tặng",
        [
            "Hộp Nhỏ",
            "Trao",
            "Tặng",
            "Yêu",
            "Thơm",
            "Xinh",
            "Quà",
            "Gói",
        ],
    ),
];
const EXTRA: [&str; 15] = [
    "Cỏ", "Mây", "Nắng", "Mưa", "Gạo", "Gió", "Sen", "Trúc", "Bông", "Táo", "Mơ", "Dừa", "Sóc",
    "Vịt", "Mèo",
];
const ENDINGS: [&str; 10] = [
    "Store", "Shop", "Studio", "House", "Corner", "Garden", "Home", "Box", "Co", "Lab",
];

fn patterns(style: &str) -> [&'static str; 8] {
    match style {
        "sang" => [
            "* Atelier",
            "* & Co.",
            "Maison *",
            "* Signature",
            "* Boutique",
            "The *",
            "* House",
            "* Élan",
        ],
        "toigian" => [
            "*.", "by *", "* Co", "* Small", "just *", "* Daily", "mono *", "* mini",
        ],
        "vui" => [
            "* Ơi!",
            "Hội *",
            "Team *",
            "* Vui",
            "Cà Khịa *",
            "* Chúa",
            "Xưởng *",
            "* Tưng Tửng",
        ],
        "viet" => [
            "* Quán",
            "* Nhà Mình",
            "* Của Tôi",
            "Tiệm *",
            "Xưởng *",
            "* Quê",
            "* Phố",
            "Vườn *",
        ],
        _ => [
            "Bé *", "Nhà *", "* Xinh", "* Nhỏ", "Mèo *", "Cún *", "* Bông", "Góc *",
        ],
    }
}

fn index(random: f64, len: usize) -> usize {
    ((random * len as f64) as usize).min(len - 1)
}

/// Draw word/pattern pairs without replacement, so even a constant random
/// source can produce a complete group of suggestions in a bounded number of steps.
pub fn names(category: &str, style: &str, mut random: impl FnMut() -> f64) -> Vec<String> {
    let (_, words) = CATEGORIES
        .iter()
        .find(|(label, _)| *label == category)
        .unwrap_or(&CATEGORIES[0]);
    let forms = patterns(style);
    let mut pool: Vec<_> = (0..words.len() * forms.len()).collect();
    let mut choices = Vec::with_capacity(12);
    while !pool.is_empty() && choices.len() < 12 {
        let candidate = pool.swap_remove(index(random(), pool.len()));
        let mut name = forms[candidate % forms.len()].replace('*', words[candidate / forms.len()]);
        for (suffixes, chance) in [(EXTRA.as_slice(), 0.35), (ENDINGS.as_slice(), 0.30)] {
            if random() < chance {
                name.push(' ');
                name.push_str(suffixes[index(random(), suffixes.len())]);
            }
        }
        if !choices.contains(&name) {
            choices.push(name);
        }
    }
    choices
}

pub fn favorite(saved: &mut Vec<String>, name: String) -> bool {
    if saved.contains(&name) {
        return false;
    }
    saved.push(name);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn covers_all_forty_category_and_style_combinations() {
        for (category, words) in CATEGORIES {
            for style in ["cute", "sang", "toigian", "vui", "viet"] {
                for r in [0., 0.31, 0.5, 0.99999] {
                    let suggestions = names(category, style, || r);
                    assert_eq!(suggestions.iter().collect::<HashSet<_>>().len(), 12);
                    assert!(
                        suggestions
                            .iter()
                            .all(|name| words.iter().any(|word| name.contains(word))
                                && !name.contains('*'))
                    );
                }
            }
        }
    }
    #[test]
    fn optional_suffixes_and_styles_are_applied() {
        assert_eq!(names("Đồ ăn", "sang", || 0.)[0], "Bếp Nhỏ Atelier Cỏ Store");
        assert_eq!(names("Nhà cửa", "viet", || 0.99999)[0], "Vườn Gọn");
    }
    #[test]
    fn existing_favorites_remain_unique() {
        let mut saved: Vec<String> = serde_json::from_str(r#"["Mây & Co."]"#).unwrap();
        assert!(!favorite(&mut saved, "Mây & Co.".into()));
        assert!(favorite(&mut saved, "Nhà Gỗ".into()));
        assert_eq!(saved, ["Mây & Co.", "Nhà Gỗ"]);
    }
}
