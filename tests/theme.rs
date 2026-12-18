use nsh_components::theme::*;
#[test]
fn contrast_and_host_preservation() {
    let mut base = tokens_of(None).unwrap();
    base.set_number("host-size", 23.);
    assert_eq!(PRESETS.len(), 9);
    for seed in PRESETS
        .iter()
        .map(|p| p.1)
        .chain([0, 0xffffff, 0x777777, 0xffff00, 0xff00ff])
    {
        let t = from_seed(seed).over(&base);
        assert_eq!(t.number("host-size"), Some(23.));
        assert_eq!(t.color("card"), base.color("card"));
        for key in ["primary", "accent"] {
            let bg = t.color(key).unwrap();
            let fg = t.color(&format!("{key}-foreground")).unwrap();
            assert!(bg.light.contrast_ratio(fg.light) >= 4.5);
            assert!(bg.dark.contrast_ratio(fg.dark) >= 4.5);
        }
    }
}
