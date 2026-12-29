//! Small symbols of the programs with agents, in one colour. The outlines are those of Simple Icons (simpleicons.org, CC0 1.0), as points on a
//! grid of 240. The names and logos belong to the services.
use crate::ui::Ui;
use smooth_compose::Painter;
use smooth_core::color::Color;
use smooth_core::Rect;

/// Words in the name of a service, and its outlines: `x y x y;x y`.
const MARKS: [(&str, &str); 2] = [
    (
        "copilot",
        "239 170 234 176 225 184 214 192 199 201 182 208 163 214 142 219 120 220 98 219 77 214 58 208 41 201 26 192 15 184 6 176 0 169 0 139 1 137 4 129 10 121 18 114 27 110 33 95 \
         33 79 34 70 37 61 41 54 49 46 59 41 70 33 77 29 92 23 110 20 120 20 139 21 148 23 163 29 170 33 181 41 190 45 195 49 202 57 205 65 207 79 207 95 213 110 222 114 230 121 236 \
         129 239 137 240 167;122 110 118 110 112 118 104 124 96 128 85 130 68 129 57 127 49 123 41 116 40 117 40 183 62 194 83 200 95 203 107 204 120 205 133 204 157 200 178 194 200 \
         183 200 117 199 116 191 123 183 127 172 129 155 130 144 128 136 124 128 118;145 143 151 144 154 149 155 153 155 173 154 176 152 180 149 182 145 183 139 181 136 176 135 173 \
         135 153 136 149 138 145 141 143;95 143 101 144 104 149 105 153 105 173 104 176 102 180 99 182 95 183 89 181 86 176 85 173 85 153 86 149 88 145 91 143;128 81 130 92 132 98 \
         137 106 141 109 149 114 156 115 166 115 175 114 181 112 185 109 188 106 190 101 192 96 192 84 192 76 190 67 187 63 183 59 178 56 172 53 163 51 152 50 140 51 133 54 129 60 \
         128 69;112 81 112 69 112 64 110 58 108 56 105 53 96 50 83 50 73 52 65 54 59 57 55 61 51 65 49 70 48 76 48 84 48 96 50 101 52 106 55 109 59 112 65 114 74 115 84 115 91 114 \
         99 109 103 106 108 98 110 92",
    ),
    ("opencode", "220 240 20 240 20 0 220 0;170 48 70 48 70 192 170 192"),
];

fn known(maker: &str) -> Option<&'static str> {
    let maker = maker.to_lowercase();
    MARKS.iter().find(|m| m.0.split('|').any(|w| maker.contains(w))).map(|m| m.1)
}
fn outlines(mark: &str, r: Rect) -> Vec<Vec<(f32, f32)>> {
    let k = r.h / 240.0;
    let points = |o: &str| {
        let n: Vec<f32> = o.split(' ').filter_map(|n| n.parse().ok()).collect();
        n.as_chunks::<2>().0.iter().map(|[x, y]| (r.x + x * k, r.y + y * k)).collect()
    };
    mark.split(';').map(points).collect()
}
/// The mark of a service, or its first letter.
pub fn draw(p: &Painter, maker: &str, r: Rect, col: Color) {
    match known(maker) {
        Some(m) => p.contours(&outlines(m, r), col),
        None => p.text(&maker.chars().next().unwrap_or('?').to_uppercase().collect::<String>(), r, Ui::style(r.h, 600, col, smooth_compose::Align::Center)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::rect;

    #[test]
    fn every_mark_is_whole_and_fits() {
        for (name, mark) in MARKS {
            let all = outlines(mark, rect(0.0, 0.0, 240.0, 240.0));
            // No number was left out as unreadable.
            assert_eq!(all.iter().map(|o| o.len() * 2).sum::<usize>(), mark.split([' ', ';']).count(), "{name}");
            assert!(all.iter().flatten().all(|p| (0.0..=240.0).contains(&p.0) && (0.0..=240.0).contains(&p.1)), "{name}");
        }
    }
    #[test]
    fn services_are_known_by_their_names() {
        assert!(["GitHub Copilot", "OpenCode"].iter().all(|m| known(m).is_some()));
        assert!(known("Budget").is_none() && known("").is_none());
    }
}
