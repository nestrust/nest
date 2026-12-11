use crate::helpers::cookies::cookie_signer::CookieSigner;
#[test]
fn rejects_missing_and_empty_secrets() {
    for secrets in [vec![], vec![String::new()], vec!["a".into(), String::new()]] {
        assert!(CookieSigner::new(secrets).is_err());
    }
}
#[test]
fn node_crypto_reference_vectors() {
    // Generated independently with Node crypto (see reports/cookie-reference-vectors.json).
    let cases = [
        (
            "value",
            "secret",
            "s:value.UOA+vmW+mLuL8RuiyJLVTAeayisNOwFidpxtdXolQ08",
        ),
        (
            "user-42",
            "secret",
            "s:user-42.4oa3uUQQCrR4/lU7ORIpIt4AAK7h0ECH3D6W7vw6jUc",
        ),
        (
            "",
            "secret",
            "s:.+eZuF5tnR65UEI+C+K3os8Jddv0wr95sOVgixTAZYWk",
        ),
        (
            "a.b.c",
            "secret",
            "s:a.b.c.s04YlQ+oImfcv3vVXui68Tmc8TvP9smAyZ2HtZOJCz4",
        ),
        (
            "héllo",
            "secret",
            "s:héllo.mbUkw/mDRabC+rH9Pu0noJ/d2uCRlDuJRTTFV10iZsQ",
        ),
        (
            "s:nested",
            "secret",
            "s:s:nested.W0WVgWqBdvDHm3/46Bgdtcmb6E7bbdZJ5ewjfIe+bEs",
        ),
        (
            "v",
            "old",
            "s:v.wknqfHbOR0Ch9qBlf3X+PTqM1PX9m5AdANOWu+XFW6U",
        ),
        (
            "v",
            "new",
            "s:v.MAo98gFPX/WGHauFmyXJucSt5Pma+n8Sb77mlbKncM4",
        ),
        (
            "a\0b",
            "é🔒",
            "s:a\0b.c0bajGMhESSKtLqccdZM7ipisrjUwpqGywmwATv3tSo",
        ),
    ];
    for (value, secret, signed) in cases {
        let signer = CookieSigner::new(secret).unwrap();
        assert_eq!(signer.sign(value).unwrap(), signed);
        assert_eq!(signer.unsign(signed).unwrap().as_deref(), Some(value));
        // A value beginning with s: is ambiguous without the optional prefix,
        // exactly as in upstream; the prefix is stripped only once.
        if !value.starts_with("s:") {
            assert_eq!(signer.unsign(&signed[2..]).unwrap().as_deref(), Some(value));
        }
    }
}
#[test]
fn rejects_tampered_and_wrong_secret() {
    let signer = CookieSigner::new("secret").unwrap();
    let signed = signer.sign("user-42").unwrap();
    for invalid in [
        signed.replace("user-42", "user-43"),
        signed[..signed.len() - 1].into(),
        format!("{signed}A"),
        format!("{signed}="),
        "s:user-42".into(),
        "user-42".into(),
        "".into(),
    ] {
        assert_eq!(signer.unsign(&invalid).unwrap(), None);
    }
    assert_eq!(
        CookieSigner::new("wrong").unwrap().unsign(&signed).unwrap(),
        None
    );
}
#[test]
fn rotation_uses_first_secret_and_verifies_all() {
    let old = CookieSigner::new("old").unwrap();
    let mut secrets = vec!["new".into(), "old".into()];
    let rotated = CookieSigner::new(secrets.clone()).unwrap();
    secrets[0] = "mutated".into();
    let v = rotated.sign("v").unwrap();
    assert_eq!(v, CookieSigner::new("new").unwrap().sign("v").unwrap());
    assert_eq!(
        rotated.unsign(&old.sign("v").unwrap()).unwrap().as_deref(),
        Some("v")
    );
    assert_eq!(old.unsign(&v).unwrap(), None);
}
#[test]
fn rotation_signer_is_safe_to_share_across_threads() {
    let signer = CookieSigner::new(vec!["new".into(), "old".into()]).unwrap();
    let barrier = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        for i in 0..8 {
            let signer = &signer;
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                for j in 0..100 {
                    let value = format!("{i}.{j}.é");
                    assert_eq!(
                        signer.unsign(&signer.sign(&value).unwrap()).unwrap(),
                        Some(value)
                    );
                }
            });
        }
    });
}

#[test]
fn config_preserves_signer_identity_and_clears_without_cross_application_leak() {
    use crate::application_config::ApplicationConfig;
    use std::sync::Arc;
    let first = ApplicationConfig::default();
    let second = ApplicationConfig::default();
    let signer = Arc::new(CookieSigner::new("first").unwrap());
    first.setCookieSigner(Some(signer.clone()));
    assert!(Arc::ptr_eq(&first.getCookieSigner().unwrap(), &signer));
    assert!(second.getCookieSigner().is_none());
    first.setCookieSigner(None);
    assert!(first.getCookieSigner().is_none());
}
