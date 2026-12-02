//! Fonts from the optional craft-fonts build input (<https://github.com/storytold/craft-fonts>).
//!
//! `build.rs` embeds every font in craft-fonts' manifest when PdfCraft is built with
//! `CRAFT_FONTS_DIR=<checkout>`; otherwise [`CRAFT_FONTS`] is empty and everything here returns
//! nothing. Callers must work either way.

/// A font from the optional craft-fonts build input, with the manifest line's face index and role
/// (`ui`, `mono`, `signature`), which the interface font stack reads.
pub use craft_fonts_build::EmbeddedFace;

include!(concat!(env!("OUT_DIR"), "/craft_fonts.rs"));

/// The `Jpan` craft-fonts faces in the order the interface prefers them: BIZ UDPGothic (a UI
/// face) first, then the rest in manifest order. Empty without craft-fonts.
pub fn ui_japanese_fonts() -> Vec<&'static EmbeddedFace> {
    let mut fonts: Vec<&EmbeddedFace> = CRAFT_FONTS.iter().filter(|f| f.has_script("Jpan")).collect();
    // Stable: manifest order within each group.
    fonts.sort_by_key(|f| f.family != "BIZ UDPGothic");
    fonts
}

/// The `Hans` craft-fonts faces for Simplified Chinese interface text, in manifest order.
/// Empty when built without craft-fonts (Chinese text then shows the font system's
/// replacement glyph, the same degraded mode as Japanese without craft-fonts).
pub fn ui_chinese_fonts() -> Vec<&'static EmbeddedFace> {
    CRAFT_FONTS.iter().filter(|f| f.has_script("Hans")).collect()
}

/// The `Arab` craft-fonts faces for Arabic-script interface text (file names, document titles),
/// in manifest order. Empty when built without craft-fonts or when it has no Arabic face.
pub fn ui_arabic_fonts() -> Vec<&'static EmbeddedFace> {
    arabic(CRAFT_FONTS.iter())
}

/// The face for Arabic text written into PDFs: the first `Arab` face. `None` when built without
/// craft-fonts or when its revision has no Arabic face.
pub fn document_arabic_font() -> Option<&'static EmbeddedFace> {
    ui_arabic_fonts().into_iter().next()
}

fn arabic<'a>(faces: impl IntoIterator<Item = &'a EmbeddedFace>) -> Vec<&'a EmbeddedFace> {
    faces.into_iter().filter(|f| f.has_script("Arab")).collect()
}

/// The `Telu` craft-fonts faces for Telugu interface text (the Telugu catalog, file names,
/// document titles), in manifest order. Empty when built without craft-fonts or when it has no
/// Telugu face.
pub fn ui_telugu_fonts() -> Vec<&'static EmbeddedFace> {
    CRAFT_FONTS.iter().filter(|f| f.has_script("Telu")).collect()
}

/// Thai faces shared by the interface and PDF text writer.
pub fn ui_thai_fonts() -> Vec<&'static EmbeddedFace> {
    CRAFT_FONTS.iter().filter(|f| f.has_script("Thai")).collect()
}

pub fn document_thai_font() -> Option<&'static EmbeddedFace> {
    ui_thai_fonts().into_iter().next()
}

/// The `Deva` craft-fonts faces for Devanagari interface text (the Hindi catalog, file names,
/// document titles), in manifest order. Empty when built without craft-fonts or when its revision
/// has no Devanagari face; a desktop build then falls back to one font already installed on the
/// machine (`SYSTEM_DEVANAGARI_FALLBACK`), and the web build shows replacement boxes.
pub fn ui_devanagari_fonts() -> Vec<&'static EmbeddedFace> {
    CRAFT_FONTS.iter().filter(|f| f.has_script("Deva")).collect()
}

/// The face for Devanagari text written into PDFs: the first `Deva` face. `None` when built
/// without craft-fonts or when its revision has no Devanagari face.
pub fn document_devanagari_font() -> Option<&'static EmbeddedFace> {
    ui_devanagari_fonts().into_iter().next()
}

/// The `Kore` craft-fonts faces for Korean interface text (file names, document titles),
/// in manifest order. Empty when built without craft-fonts or when it has no Korean face.
pub fn ui_korean_fonts() -> Vec<&'static EmbeddedFace> {
    CRAFT_FONTS.iter().filter(|f| f.has_script("Kore")).collect()
}

/// The face for Korean text written into PDFs: the default Korean face — NanumGothic Regular,
/// then any NanumGothic, then Hakgyoansim Namu Regular, then any Namu, else the first `Kore`
/// face with style `Regular`, else any `Kore` face. The default is picked by name, never by
/// manifest order. `None` without craft-fonts or without a Korean face.
pub fn document_korean_font() -> Option<&'static EmbeddedFace> {
    korean_default_face(CRAFT_FONTS)
}

fn korean_default_face(faces: &[EmbeddedFace]) -> Option<&EmbeddedFace> {
    let kore = || faces.iter().filter(|f| f.has_script("Kore"));
    kore()
        .find(|f| f.family == "NanumGothic" && f.style == "Regular")
        .or_else(|| kore().find(|f| f.family == "NanumGothic"))
        .or_else(|| kore().find(|f| f.family == "Hakgyoansim Namu" && f.style == "Regular"))
        .or_else(|| kore().find(|f| f.family == "Hakgyoansim Namu"))
        .or_else(|| korean_face(faces))
}

fn korean_face(faces: &[EmbeddedFace]) -> Option<&EmbeddedFace> {
    let kore = || faces.iter().filter(|f| f.has_script("Kore"));
    kore().find(|f| f.style == "Regular").or_else(|| kore().next())
}

/// Every `Kore` face that can stand in for the document text, the best match for the style first
/// (the face a serif/sans and bold request asks for), then the others. Not every face has every
/// glyph a line may need, so a caller can move on to the next one. Empty without craft-fonts or
/// without a Korean face.
///
/// Serif text prefers the 명조 face (Hakgyoansim Sangjang R), sans text the 고딕 one (Hakgyoansim
/// Chulseokbu TTF, which has no Regular: Light stands in for it, Bold only for bold requests).
/// Missing faces degrade in this order — a serif request without Sangjang draws the sans face, and
/// a bold request without a Bold face draws Light — and no weight is ever synthesized.
pub fn document_korean_fonts_for_style(serif: bool, bold: bool) -> Vec<&'static EmbeddedFace> {
    korean_faces_for_style(CRAFT_FONTS, serif, bold)
}

/// The Korean face a PDF font name names, when PdfCraft wrote it: a generated Type 3 font's
/// `/FontName` is the face's family and style with spaces removed (`HakgyoansimSangjangR-Regular`,
/// `HakgyoansimChulseokbuTTF-Bold`). A subset's six-letter tag and `+` prefix are ignored.
/// `None` for any other name, including a face this build does not have.
pub fn document_korean_face_named(base_font: &str) -> Option<&'static EmbeddedFace> {
    korean_face_named(CRAFT_FONTS, base_font)
}

fn korean_face_named<'a>(faces: &'a [EmbeddedFace], base_font: &str) -> Option<&'a EmbeddedFace> {
    let name = base_font
        .split_once('+')
        .filter(|(tag, _)| tag.len() == 6 && tag.bytes().all(|b| b.is_ascii_uppercase()))
        .map_or(base_font, |(_, name)| name);
    let name = name.replace(' ', "").to_ascii_lowercase();
    faces.iter().filter(|f| f.has_script("Kore")).find(|f| format!("{}-{}", f.family, f.style).replace(' ', "").to_ascii_lowercase() == name)
}

fn korean_faces_for_style(faces: &[EmbeddedFace], serif: bool, bold: bool) -> Vec<&EmbeddedFace> {
    let kore = || faces.iter().filter(|f| f.has_script("Kore"));
    let chulseokbu = |style: &str| kore().find(|f| f.family == "Hakgyoansim Chulseokbu TTF" && f.style == style);
    let mut preferred: Vec<&EmbeddedFace> = Vec::new();
    if serif {
        preferred.extend(kore().find(|f| f.family == "Hakgyoansim Sangjang R" && f.style == "Regular"));
        preferred.extend(chulseokbu(if bold { "Bold" } else { "Light" }));
    } else {
        preferred.extend(chulseokbu(if bold { "Bold" } else { "Light" }));
        preferred.extend(chulseokbu("Light"));
    }
    preferred.extend(korean_default_face(faces));
    let mut out: Vec<&EmbeddedFace> = Vec::new();
    for face in preferred {
        if !out.iter().any(|f| std::ptr::eq(*f, face)) {
            out.push(face);
        }
    }
    out
}

/// The `Hebr` craft-fonts faces for Hebrew interface text (file names, document titles, text
/// being edited), in manifest order. Empty when built without craft-fonts or when it has no
/// Hebrew face.
pub fn ui_hebrew_fonts() -> Vec<&'static EmbeddedFace> {
    CRAFT_FONTS.iter().filter(|f| f.has_script("Hebr")).collect()
}

/// The face for Hebrew text written into PDFs: the `Hebr` face of the asked weight, else its
/// Regular, else any `Hebr` face. `None` without craft-fonts or without a Hebrew face.
pub fn document_hebrew_font(bold: bool) -> Option<&'static EmbeddedFace> {
    hebrew_face(CRAFT_FONTS, bold)
}

fn hebrew_face(faces: &[EmbeddedFace], bold: bool) -> Option<&EmbeddedFace> {
    let hebr = || faces.iter().filter(|f| f.has_script("Hebr"));
    let style = if bold { "Bold" } else { "Regular" };
    hebr().find(|f| f.style == style).or_else(|| hebr().find(|f| f.style == "Regular")).or_else(|| hebr().next())
}

/// Interface CJK faces in fallback order for the UI language: Simplified Chinese first when
/// `prefer_hans`, otherwise Japanese first (the historical default).
///
/// The order matters beyond glyph shapes. egui renders each character with the FIRST face that
/// has its glyph, so with Japanese first a Simplified-only character (e.g. U+6B22 欢, absent
/// from Japanese faces) lands in a different face than its neighbours; the mixed vertical
/// metrics then sink it below the line. Preferring the UI language's face keeps one line in
/// one face with one baseline.
pub fn ui_cjk_fonts(prefer_hans: bool) -> Vec<&'static EmbeddedFace> {
    order_cjk(CRAFT_FONTS.iter(), prefer_hans)
}

fn order_cjk<'a>(faces: impl IntoIterator<Item = &'a EmbeddedFace>, prefer_hans: bool) -> Vec<&'a EmbeddedFace> {
    let mut out: Vec<&'a EmbeddedFace> = faces.into_iter().filter(|f| f.has_script("Hans") || f.has_script("Jpan")).collect();
    let first = if prefer_hans { "Hans" } else { "Jpan" };
    // The preferred script's faces first (a face covering both counts as preferred); within each
    // group the Japanese UI face (BIZ UDPGothic, not a serif) leads, otherwise manifest order
    // (the sort is stable).
    out.sort_by_key(|f| (!f.has_script(first), f.family != "BIZ UDPGothic"));
    out
}

/// The face for Japanese text written into PDFs (serif document text): Shippori Mincho, then
/// BIZ UDMincho, then any other regular `Jpan` face. `None` without craft-fonts.
pub fn document_japanese_font() -> Option<&'static EmbeddedFace> {
    document_face(CRAFT_FONTS, true, false)
}

/// A real Japanese document face matching serif/sans and weight where available.
/// Sans text prefers BIZ UDPGothic Bold or Regular. Missing weights fall back to Regular;
/// serif text keeps the document Mincho preference. No synthetic weight or slant is applied.
/// `None` without craft-fonts. The small web input currently has only Gothic Regular.
pub fn document_japanese_font_for_style(serif: bool, bold: bool) -> Option<&'static EmbeddedFace> {
    document_face(CRAFT_FONTS, serif, bold)
}

/// Every `Jpan` face that can stand in for the document text, the best match for the style first
/// (the face [`document_japanese_font_for_style`] returns), then the others. Not every face has
/// every glyph (their coverage of e.g. Cyrillic differs), so a caller can move on to the next one.
/// Empty without craft-fonts.
pub fn document_japanese_fonts_for_style(serif: bool, bold: bool) -> Vec<&'static EmbeddedFace> {
    document_faces(CRAFT_FONTS, serif, bold)
}

/// The scripts the bundled Inter faces are for.
static LATIN_SCRIPTS: &[&str] = &["Latn", "Cyrl", "Grek"];

/// The bundled Latin document faces (`assets/fonts`, OFL): every build has them, unlike
/// craft-fonts. The Japanese faces carry only part of the Cyrillic (`привет` yes, Uzbek `қизил`
/// and Kazakh `әже` no), so letters like қ, ғ, ҳ, ә, ө, ү, ұ and һ have no face at all without
/// these.
static INTER_REGULAR_FACE: EmbeddedFace = EmbeddedFace {
    family: "Inter",
    style: "Regular",
    scripts: LATIN_SCRIPTS,
    index: 0,
    bytes: include_bytes!("../../../assets/fonts/Inter-Regular.ttf"),
    role: None,
};
static INTER_SEMIBOLD_FACE: EmbeddedFace = EmbeddedFace {
    family: "Inter",
    style: "SemiBold",
    scripts: LATIN_SCRIPTS,
    index: 0,
    bytes: include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"),
    role: None,
};

/// The face for Latin, Greek and Cyrillic text written into PDFs: the bundled Inter Regular, or
/// SemiBold for bold text. Present in every build, crafted ones included.
pub fn document_latin_fonts(bold: bool) -> Vec<&'static EmbeddedFace> {
    vec![if bold { &INTER_SEMIBOLD_FACE } else { &INTER_REGULAR_FACE }]
}

fn document_face(faces: &[EmbeddedFace], serif: bool, bold: bool) -> Option<&EmbeddedFace> {
    document_faces(faces, serif, bold).into_iter().next()
}

fn document_faces(faces: &[EmbeddedFace], serif: bool, bold: bool) -> Vec<&EmbeddedFace> {
    let jpan = || faces.iter().filter(|f| f.has_script("Jpan"));
    let mut preferred: Vec<&EmbeddedFace> = Vec::new();
    if !serif {
        let style = if bold { "Bold" } else { "Regular" };
        preferred.extend(jpan().find(|f| f.family == "BIZ UDPGothic" && f.style == style));
        preferred.extend(jpan().find(|f| f.family == "BIZ UDPGothic" && f.style == "Regular"));
    }
    for family in ["Shippori Mincho", "BIZ UDMincho"] {
        preferred.extend(jpan().find(|f| f.family == family && f.style == "Regular"));
    }
    let mut out: Vec<&EmbeddedFace> = Vec::new();
    for face in preferred.into_iter().chain(jpan().filter(|f| f.style == "Regular")).chain(jpan()) {
        if !out.iter().any(|f| std::ptr::eq(*f, face)) {
            out.push(face);
        }
    }
    out
}

const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn find(family: &str, style: &str) -> Option<&'static [u8]> {
    let mut i = 0;
    while i < CRAFT_FONTS.len() {
        let f = &CRAFT_FONTS[i];
        if str_eq(f.family, family) && str_eq(f.style, style) {
            return Some(f.bytes);
        }
        i += 1;
    }
    None
}

/// Shippori Mincho Regular from craft-fonts, the preferred face for Japanese document text.
/// `None` when PdfCraft was built without craft-fonts.
pub static SHIPPORI_MINCHO: Option<&[u8]> = find("Shippori Mincho", "Regular");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cjk_fallback_order_follows_the_ui_language() {
        // Synthetic faces: order_cjk must not depend on the real build input.
        static BYTES: &[u8] = b"fake";
        static LATN: &[&str] = &["Latn"];
        static JPAN_LATN: &[&str] = &["Jpan", "Latn"];
        static HANS_LATN: &[&str] = &["Hans", "Latn"];
        let biz_bold = EmbeddedFace { family: "BIZ UDPGothic", style: "Bold", scripts: JPAN_LATN, index: 0, bytes: BYTES, role: None };
        let biz = EmbeddedFace { family: "BIZ UDPGothic", style: "Regular", scripts: JPAN_LATN, index: 0, bytes: BYTES, role: None };
        let hans = EmbeddedFace { family: "FakeHans", style: "Regular", scripts: HANS_LATN, index: 0, bytes: BYTES, role: None };
        let inter = EmbeddedFace { family: "Inter", style: "Regular", scripts: LATN, index: 0, bytes: BYTES, role: None };
        let faces = [biz_bold, biz, hans, inter];
        // Chinese mode: the Hans group first (manifest order), then Japanese.
        let zh: Vec<&str> = order_cjk([&faces[0], &faces[2], &faces[1]], true).iter().map(|f| f.family).collect();
        assert_eq!(zh, ["FakeHans", "BIZ UDPGothic", "BIZ UDPGothic"]);
        // Japanese mode keeps the historical default: the Japanese UI face first.
        let ja: Vec<&str> = order_cjk([&faces[0], &faces[2], &faces[1]], false).iter().map(|f| f.family).collect();
        assert_eq!(ja, ["BIZ UDPGothic", "BIZ UDPGothic", "FakeHans"]);
        // Latin-only faces are never interface CJK fallbacks.
        assert!(order_cjk(&faces, true).iter().all(|f| f.has_script("Hans") || f.has_script("Jpan")));
        // A serif listed first in the manifest never leads the Japanese group, in either mode.
        let mincho = EmbeddedFace { family: "Shippori Mincho", style: "Regular", scripts: JPAN_LATN, index: 0, bytes: BYTES, role: None };
        let zh: Vec<&str> = order_cjk([&mincho, &faces[2], &faces[1]], true).iter().map(|f| f.family).collect();
        assert_eq!(zh, ["FakeHans", "BIZ UDPGothic", "Shippori Mincho"]);
        let ja: Vec<&str> = order_cjk([&mincho, &faces[2], &faces[1]], false).iter().map(|f| f.family).collect();
        assert_eq!(ja, ["BIZ UDPGothic", "Shippori Mincho", "FakeHans"]);
    }

    #[test]
    fn document_faces_match_style_without_inventing_missing_weights() {
        let faces = [
            EmbeddedFace { family: "Shippori Mincho", style: "Regular", scripts: &["Jpan"], index: 0, role: None, bytes: b"serif" },
            EmbeddedFace { family: "BIZ UDPGothic", style: "Regular", scripts: &["Jpan"], index: 0, role: None, bytes: b"sans" },
            EmbeddedFace { family: "BIZ UDPGothic", style: "Bold", scripts: &["Jpan"], index: 0, role: None, bytes: b"bold" },
            EmbeddedFace { family: "BIZ UDPGothic", style: "Bold", scripts: &["Latn"], index: 0, role: None, bytes: b"not-japanese" },
        ];
        assert_eq!(document_face(&faces, false, false).unwrap().bytes, b"sans");
        assert_eq!(document_face(&faces, false, true).unwrap().bytes, b"bold");
        assert_eq!(document_face(&faces, true, false).unwrap().bytes, b"serif");
        assert_eq!(document_face(&faces, true, true).unwrap().bytes, b"serif");
        assert_eq!(document_face(&faces[..2], false, true).unwrap().bytes, b"sans");
        assert_eq!(document_face(&faces[..1], false, true).unwrap().bytes, b"serif");
        // Every Japanese face is a candidate, the style's match first and none twice.
        let order: Vec<&[u8]> = document_faces(&faces, false, true).iter().map(|f| f.bytes).collect();
        assert_eq!(order, [b"bold".as_slice(), b"sans", b"serif"]);
        let order: Vec<&[u8]> = document_faces(&faces, true, false).iter().map(|f| f.bytes).collect();
        assert_eq!(order, [b"serif".as_slice(), b"sans", b"bold"]);
        assert!(document_face(&faces[3..], false, true).is_none());
        assert!(document_face(&[], false, true).is_none());
    }

    #[test]
    fn arabic_faces_are_picked_by_script_in_manifest_order() {
        // Synthetic faces: the filter must not depend on the real build input.
        static BYTES: &[u8] = b"fake";
        static ARAB_LATN: &[&str] = &["Arab", "Latn"];
        static JPAN: &[&str] = &["Jpan"];
        let naskh = EmbeddedFace { family: "FakeNaskh", style: "Regular", scripts: ARAB_LATN, index: 0, bytes: BYTES, role: None };
        let biz = EmbeddedFace { family: "BIZ UDPGothic", style: "Regular", scripts: JPAN, index: 0, bytes: BYTES, role: None };
        let kufi = EmbeddedFace { family: "FakeKufi", style: "Regular", scripts: ARAB_LATN, index: 0, bytes: BYTES, role: None };
        let faces = [naskh, biz, kufi];
        let ar: Vec<&str> = arabic(&faces).iter().map(|f| f.family).collect();
        assert_eq!(ar, ["FakeNaskh", "FakeKufi"]);
        // An Arabic face is never a CJK fallback, and the other way round.
        assert!(order_cjk(&faces, false).iter().all(|f| f.family == "BIZ UDPGothic"));
        assert_eq!(ui_arabic_fonts().len(), CRAFT_FONTS.iter().filter(|f| f.has_script("Arab")).count());
    }

    #[test]
    fn hebrew_document_faces_follow_the_weight() {
        static HEBR_LATN: &[&str] = &["Hebr", "Latn"];
        let faces = [
            EmbeddedFace { family: "BIZ UDPGothic", style: "Bold", scripts: &["Jpan"], index: 0, role: None, bytes: b"not-hebrew" },
            EmbeddedFace { family: "FakeHebrew", style: "Regular", scripts: HEBR_LATN, index: 0, role: None, bytes: b"regular" },
            EmbeddedFace { family: "FakeHebrew", style: "Bold", scripts: HEBR_LATN, index: 0, role: None, bytes: b"bold" },
        ];
        assert_eq!(hebrew_face(&faces, false).map(|f| f.bytes), Some(&b"regular"[..]));
        assert_eq!(hebrew_face(&faces, true).map(|f| f.bytes), Some(&b"bold"[..]));
        // No bold face: Regular, never a face of another script.
        assert_eq!(hebrew_face(&faces[..2], true).map(|f| f.bytes), Some(&b"regular"[..]));
        assert!(hebrew_face(&faces[..1], false).is_none());
        assert_eq!(ui_hebrew_fonts().len(), CRAFT_FONTS.iter().filter(|f| f.has_script("Hebr")).count());
        assert_eq!(document_hebrew_font(false).is_some(), CRAFT_FONTS.iter().any(|f| f.has_script("Hebr")));
    }

    /// `build.rs` embeds the Japanese CJK faces whole and any other CJK face only up to
    /// `MAX_OTHER_CJK_BYTES` (the explicitly pinned native-only LXGW UI fallback has a separate
    /// 16 MiB cap), so a checkout with a large Chinese or Korean face (craft-fonts has the
    /// 16.4 MB Noto Sans CJK SC) leaves it out. The four Japanese faces of the pinned craft-fonts
    /// are 24.1 MB.
    #[test]
    fn cjk_faces_follow_the_size_rule() {
        use crate::cjk_scripts::{MAX_NATIVE_UI_CJK_BYTES, MAX_OTHER_CJK_BYTES, NATIVE_UI_CJK_FAMILIES, WHOLE_CJK_FAMILIES, is_cjk_script};
        // A tag can carry a region after the code: craft-fonts tags Noto Sans HK UI `Hant-HK`.
        assert!(["Hant-HK", "Hans", "Jpan", "Hang"].iter().all(|s| is_cjk_script(s)));
        assert!(!["Latn", "Arab", "Hebr"].iter().any(|s| is_cjk_script(s)));
        let cjk = CRAFT_FONTS.iter().filter(|f| f.scripts.iter().any(|s| is_cjk_script(s)));
        let (whole, other): (Vec<&EmbeddedFace>, Vec<&EmbeddedFace>) = cjk.partition(|f| WHOLE_CJK_FAMILIES.contains(&f.family));
        for face in &other {
            let len = face.bytes.len();
            let native_ui = NATIVE_UI_CJK_FAMILIES.contains(&face.family);
            assert!(!cfg!(target_arch = "wasm32") || !native_ui, "native UI face in web payload");
            let cap = if native_ui { MAX_NATIVE_UI_CJK_BYTES } else { MAX_OTHER_CJK_BYTES };
            assert!(u64::try_from(len).is_ok_and(|n| n <= cap), "{} is embedded at {len} bytes", face.name());
        }
        let bytes: usize = whole.iter().map(|f| f.bytes.len()).sum();
        assert!(bytes < 25_000_000, "{bytes} bytes of Japanese faces");
    }

    /// The bundled Inter faces carry the Latin, Greek and Cyrillic letters the craft-fonts faces
    /// lack: Uzbek қ ғ ҳ, Kazakh ә ө ү ұ һ, Ukrainian ї є ґ, Greek. This one runs with or without
    /// CRAFT_FONTS_DIR (#2593).
    #[test]
    fn latin_faces_carry_the_letters_the_japanese_faces_lack() {
        for face in document_latin_fonts(false).into_iter().chain(document_latin_fonts(true)) {
            for ch in ['қ', 'ғ', 'ҳ', 'ә', 'ө', 'ү', 'ұ', 'һ', 'ї', 'є', 'ґ', 'ё', 'α', 'β', 'γ', '≥', '≈'] {
                assert!(crate::japanese_glyph_from(face, ch).is_ok(), "{} has no {ch}", face.name());
            }
        }
        assert_eq!(document_latin_fonts(false)[0].style, "Regular");
        assert_eq!(document_latin_fonts(true)[0].style, "SemiBold");
    }

    #[test]
    fn craft_fonts_are_optional_and_consistent() {
        // Holds with or without CRAFT_FONTS_DIR.
        assert_eq!(SHIPPORI_MINCHO.is_some(), CRAFT_FONTS.iter().any(|f| f.family == "Shippori Mincho" && f.style == "Regular"));
        assert_eq!(document_japanese_font().is_some(), CRAFT_FONTS.iter().any(|f| f.has_script("Jpan")));
        let ui = ui_japanese_fonts();
        assert_eq!(ui.len(), CRAFT_FONTS.iter().filter(|f| f.has_script("Jpan")).count());
        let ui_zh = ui_chinese_fonts();
        assert_eq!(ui_zh.len(), CRAFT_FONTS.iter().filter(|f| f.has_script("Hans")).count());
        if CRAFT_FONTS.is_empty() {
            eprintln!("built without craft-fonts (CRAFT_FONTS_DIR unset): no Japanese faces, as expected");
            assert!(SHIPPORI_MINCHO.is_none() && ui.is_empty() && ui_zh.is_empty());
            return;
        }
        assert!(CRAFT_FONTS.iter().all(|f| !f.bytes.is_empty()));
        if CRAFT_FONTS.iter().any(|f| f.family == "BIZ UDPGothic") {
            assert_eq!(ui.first().map(|f| f.family), Some("BIZ UDPGothic"));
        }
        assert_eq!(document_japanese_font().map(|f| f.family), Some("Shippori Mincho"));
    }

    #[test]
    fn korean_faces_follow_the_style_without_inventing_weights() {
        fn kore(family: &'static str, style: &'static str, bytes: &'static [u8]) -> EmbeddedFace {
            EmbeddedFace { family, style, scripts: &["Kore", "Latn"], index: 0, bytes, role: None }
        }
        // Manifest order: NanumGothic, Namu Light, …, Namu Regular, Sangjang, Chulseokbu Light,
        // Chulseokbu Bold.
        let faces = [
            kore("NanumGothic", "Regular", b"nanum"),
            kore("Hakgyoansim Namu", "Light", b"namu-light"),
            EmbeddedFace { family: "BIZ UDPGothic", style: "Regular", scripts: &["Jpan"], index: 0, bytes: b"not-korean", role: None },
            kore("Hakgyoansim Namu", "Regular", b"namu"),
            kore("Hakgyoansim Sangjang R", "Regular", b"sangjang"),
            kore("Hakgyoansim Chulseokbu TTF", "Light", b"chul-light"),
            kore("Hakgyoansim Chulseokbu TTF", "Bold", b"chul-bold"),
        ];
        let order = |faces: &[EmbeddedFace], serif: bool, bold: bool| -> Vec<&[u8]> {
            korean_faces_for_style(faces, serif, bold).iter().map(|f| f.bytes).collect()
        };
        // The default face is NanumGothic by name, never by manifest order: even a fixture that
        // lists Namu first defaults to Nanum. Dropping Nanum falls back to Namu (Regular over a
        // listed-first Light), and without either the first Kore Regular wins.
        assert_eq!(korean_default_face(&faces).map(|f| f.bytes), Some(&b"nanum"[..]));
        let namu_first = [kore("Hakgyoansim Namu", "Regular", b"namu"), kore("NanumGothic", "Regular", b"nanum")];
        assert_eq!(korean_default_face(&namu_first).map(|f| f.bytes), Some(&b"nanum"[..]));
        // The UI chain still follows the manifest (its head is the first listed Kore face) while
        // the code default stays Nanum — determinism both ways.
        assert_eq!(namu_first.iter().find(|f| f.has_script("Kore")).map(|f| f.bytes), Some(&b"namu"[..]));
        assert_eq!(korean_default_face(&namu_first).map(|f| f.bytes), Some(&b"nanum"[..]));
        assert_eq!(korean_default_face(&faces[1..]).map(|f| f.bytes), Some(&b"namu"[..]));
        assert_eq!(korean_default_face(&faces[1..2]).map(|f| f.bytes), Some(&b"namu-light"[..]));
        assert!(korean_default_face(&faces[2..3]).is_none());
        // Each style picks its own family, in order, and no face twice; Nanum's presence leaves
        // the serif/sans heads alone and only moves the chain's tail (the default).
        assert_eq!(order(&faces, true, false), [b"sangjang".as_slice(), b"chul-light", b"nanum"]);
        assert_eq!(order(&faces, true, true), [b"sangjang".as_slice(), b"chul-bold", b"nanum"]);
        assert_eq!(order(&faces, false, false), [b"chul-light".as_slice(), b"nanum"]);
        assert_eq!(order(&faces, false, true), [b"chul-bold".as_slice(), b"chul-light", b"nanum"]);
        for (serif, bold) in [(true, false), (true, true), (false, false), (false, true)] {
            let styled = korean_faces_for_style(&faces, serif, bold);
            assert_eq!(styled.last().map(|f| f.bytes), korean_default_face(&faces).map(|f| f.bytes), "the default is the chain's tail");
        }
        // Missing families degrade in order; a serif request without Sangjang degrades to the sans
        // face, and a bold request without Bold draws Light — no weight is ever synthesized.
        let without_sangjang = [
            kore("NanumGothic", "Regular", b"nanum"),
            kore("Hakgyoansim Namu", "Light", b"namu-light"),
            kore("Hakgyoansim Namu", "Regular", b"namu"),
            kore("Hakgyoansim Chulseokbu TTF", "Light", b"chul-light"),
            kore("Hakgyoansim Chulseokbu TTF", "Bold", b"chul-bold"),
        ];
        assert_eq!(order(&without_sangjang, true, false), [b"chul-light".as_slice(), b"nanum"]);
        assert_eq!(order(&without_sangjang, true, true), [b"chul-bold".as_slice(), b"nanum"]);
        let without_chulseokbu = [
            kore("NanumGothic", "Regular", b"nanum"),
            kore("Hakgyoansim Namu", "Light", b"namu-light"),
            kore("Hakgyoansim Namu", "Regular", b"namu"),
            kore("Hakgyoansim Sangjang R", "Regular", b"sangjang"),
        ];
        assert_eq!(order(&without_chulseokbu, true, false), [b"sangjang".as_slice(), b"nanum"]);
        assert_eq!(order(&without_chulseokbu, true, true), [b"sangjang".as_slice(), b"nanum"]);
        assert_eq!(order(&without_chulseokbu, false, true), [b"nanum".as_slice()]);
        let without_namu = [
            kore("NanumGothic", "Regular", b"nanum"),
            kore("Hakgyoansim Sangjang R", "Regular", b"sangjang"),
            kore("Hakgyoansim Chulseokbu TTF", "Light", b"chul-light"),
            kore("Hakgyoansim Chulseokbu TTF", "Bold", b"chul-bold"),
        ];
        assert_eq!(order(&without_namu, true, false), [b"sangjang".as_slice(), b"chul-light", b"nanum"]);
        // The default itself degrades to the old rule (first Kore Regular) without its named
        // faces: here Nanum is still present, so drop it too before checking Sangjang.
        let without_nanum = [
            kore("Hakgyoansim Sangjang R", "Regular", b"sangjang"),
            kore("Hakgyoansim Chulseokbu TTF", "Light", b"chul-light"),
            kore("Hakgyoansim Chulseokbu TTF", "Bold", b"chul-bold"),
        ];
        assert_eq!(order(&without_nanum, false, false), [b"chul-light".as_slice(), b"sangjang"]);
        assert_eq!(korean_default_face(&without_nanum).map(|f| f.bytes), Some(&b"sangjang"[..]));
        assert!(
            korean_faces_for_style(
                &[EmbeddedFace { family: "BIZ UDPGothic", style: "Regular", scripts: &["Jpan"], index: 0, bytes: b"not-korean", role: None }],
                false,
                false
            )
            .is_empty()
        );
        assert!(korean_faces_for_style(&[], true, true).is_empty());
    }

    /// A merged checkout (the release and gate input) carries a Korean document face; a build
    /// without craft-fonts has none, and the replacement path says so rather than drawing `?`.
    #[test]
    fn korean_document_face_is_present_in_a_merged_checkout() {
        // The plain upstream checkout carries the Japanese and other faces but no `Kore` one, and
        // the suite must stay green there; the merged input, or a required build, must have it.
        let merged = std::env::var_os("CRAFT_FONTS_REQUIRED").is_some() || CRAFT_FONTS.iter().any(|f| f.has_script("Kore"));
        if !merged {
            eprintln!("skipping korean_document_face_is_present_in_a_merged_checkout: no merged Korean input");
            return;
        }
        assert!(document_korean_font().is_some(), "a build with the merged input or CRAFT_FONTS_REQUIRED must carry a Kore face for document text");
        assert_eq!(document_korean_font().map(|f| f.family), Some("NanumGothic"));
    }

    #[test]
    fn korean_apis_match_the_build_input() {
        // Holds with and without CRAFT_FONTS_DIR.
        assert_eq!(ui_korean_fonts().len(), CRAFT_FONTS.iter().filter(|f| f.has_script("Kore")).count());
        assert_eq!(document_korean_font().is_some(), CRAFT_FONTS.iter().any(|f| f.has_script("Kore")));
        assert!(document_korean_font().is_none_or(|f| f.has_script("Kore")));
        for (serif, bold) in [(false, false), (false, true), (true, false), (true, true)] {
            let styled = document_korean_fonts_for_style(serif, bold);
            assert_eq!(styled.is_empty(), !CRAFT_FONTS.iter().any(|f| f.has_script("Kore")));
            assert!(styled.iter().all(|f| f.has_script("Kore")));
            // The style's own face leads; the default face is never dropped from the chain.
            match (document_korean_font(), styled.last().copied()) {
                (Some(d), Some(f)) => {
                    assert!(std::ptr::eq(f, d), "the chain tail is {} {}, not the default face {} {}", f.family, f.style, d.family, d.style)
                }
                (None, None) => {}
                _ => panic!("the chain and the default face disagree"),
            }
        }
        if CRAFT_FONTS.iter().any(|f| f.family == "NanumGothic") {
            assert_eq!(document_korean_font().map(|f| f.family), Some("NanumGothic"));
        }
        // A generated Type 3 face's descriptor name (family and style, spaces removed) names
        // exactly that face again, with or without a subset tag.
        for face in ui_korean_fonts() {
            let descriptor = format!("{}-{}", face.family, face.style).replace(' ', "");
            assert!(document_korean_face_named(&descriptor).is_some_and(|f| std::ptr::eq(f, face)), "{descriptor}");
            let tagged = format!("ABCDEF+{descriptor}");
            assert!(document_korean_face_named(&tagged).is_some_and(|f| std::ptr::eq(f, face)), "{tagged}");
        }
        assert!(document_korean_face_named("Helvetica").is_none());
        assert!(document_korean_face_named("HakgyoansimSangjangR").is_none(), "a family alone is not a face");
    }
}
