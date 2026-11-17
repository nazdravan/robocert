//! Verificări ale fișierelor de ambalare: Robocert nu trebuie să se confunde
//! cu Cangurul sau cu Furnica (aceleași scripturi, alt program).

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// UpgradeCode-ul MSI e al Robocertului: unul copiat de la Cangurul sau de la
/// Furnica ar face ca instalarea Robocertului să dezinstaleze celălalt program.
#[test]
fn msi_upgrade_code_is_our_own() {
    let wxs = read("packaging/windows/robocert.wxs");
    let code = wxs
        .split("UpgradeCode=\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .expect("UpgradeCode");
    assert_eq!(code.len(), 36, "{code}");
    for other in [
        "B8F192C8-B465-4E71-B7C1-A66922A15892", // Cangurul
        "069C4AC2-EF25-4133-9D50-470401065F39", // Furnica
    ] {
        assert!(!code.eq_ignore_ascii_case(other), "UpgradeCode copiat: {code}");
    }
}

/// Fișierele .rbc sunt RTF, nu text simplu, și nu mai e nimic despre cangur.
#[test]
fn rbc_association_is_rtf_and_robocert() {
    let wxs = read("packaging/windows/robocert.wxs");
    assert!(wxs.contains(r#"<Extension Id="rbc" ContentType="application/rtf">"#));
    let mime = read("packaging/linux/robocert-mime.xml");
    assert!(mime.contains(r#"<sub-class-of type="text/rtf"/>"#));
    assert!(mime.contains(r#"<glob pattern="*.rbc"/>"#));
    let plist = read("packaging/macos/Info.plist");
    for (name, text) in [("wxs", &wxs), ("mime", &mime), ("plist", &plist)] {
        let low = text.to_lowercase();
        for w in ["cangur", "кенгуру", "kangaroo", ".cng"] {
            assert!(!low.contains(w), "{name} conține {w}");
        }
    }
}
