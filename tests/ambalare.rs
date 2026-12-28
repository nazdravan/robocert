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

/// Release-ul se publică doar dacă toate joburile de care depinde au reușit.
#[test]
fn release_requires_every_job_to_succeed() {
    let yml = read(".github/workflows/release.yml");
    let job = yml.split("\n  release:\n").nth(1).expect("jobul release");
    let needs = job
        .split("needs: [")
        .nth(1)
        .and_then(|s| s.split(']').next())
        .expect("needs");
    for name in needs.split(',').map(str::trim) {
        assert!(
            job.contains(&format!("needs.{name}.result == 'success'")),
            "release nu cere reușita jobului {name}"
        );
    }
    let check = job.find("packaging/release-complet.sh").expect("verificarea pachetelor");
    assert!(check < job.find("gh release create").unwrap());
}

/// Fără un pachet (la 2.1.0 a lipsit cel de macOS), verificarea oprește publicarea.
/// Lista e aceeași cu cea a paginii de prezentare.
#[cfg(unix)]
#[test]
fn incomplete_release_is_rejected() {
    let build = read("site/build.py");
    let kinds = build
        .split("ASSET_KINDS = {")
        .nth(1)
        .and_then(|s| s.split('}').next())
        .unwrap();
    let names: Vec<String> = kinds
        .lines()
        .filter_map(|l| l.split('"').nth(3))
        .filter(|s| *s != "SHA256SUMS.txt")
        .map(|s| format!("robocert-9.8.7-{s}"))
        .collect();
    assert_eq!(names.len(), 9);

    let dir = std::env::temp_dir().join(format!("robocert-release-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let check = || {
        std::process::Command::new("bash")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/release-complet.sh"))
            .args([dir.to_str().unwrap(), "9.8.7"])
            .output()
            .unwrap()
    };
    for n in &names {
        std::fs::write(dir.join(n), "x").unwrap();
    }
    let all = check();
    let without: Vec<_> = names
        .iter()
        .map(|n| {
            std::fs::remove_file(dir.join(n)).unwrap();
            let out = check();
            std::fs::write(dir.join(n), "x").unwrap();
            (n, out)
        })
        .collect();
    std::fs::remove_dir_all(&dir).unwrap();

    assert!(all.status.success(), "{}", String::from_utf8_lossy(&all.stderr));
    for (n, out) in without {
        assert!(!out.status.success(), "a trecut fără {n}");
        assert!(String::from_utf8_lossy(&out.stderr).contains(n.as_str()), "{n}");
    }
}
