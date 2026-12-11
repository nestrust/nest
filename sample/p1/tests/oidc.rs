use std::time::Duration;

use nest_authentication::{OidcError, OidcOptions, OidcService};

#[tokio::test]
#[ignore = "requires the P1 Keycloak container"]
async fn oidc_discovers_keycloak_and_validates_the_authorization_code() {
    let issuer = std::env::var("P1_OIDC_ISSUER").unwrap();
    let service = OidcService::discover(OidcOptions {
        issuer: issuer.clone(),
        client_id: "nest-p1".into(),
        client_secret: Some("local-p1-test-client".into()),
        redirect_uri: "http://127.0.0.1:18181/callback".into(),
        scopes: vec!["email".into()],
        timeout: Duration::from_secs(8),
    })
    .await
    .unwrap();

    let bad = service.authorize();
    assert!(matches!(
        service
            .exchange(bad, "wrong-state".into(), "fake-code".into())
            .await,
        Err(OidcError::InvalidState)
    ));

    let pending = service.authorize();
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let login_page = http
        .get(pending.url.clone())
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let cookies = login_page
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok()?.split(';').next())
        .collect::<Vec<_>>()
        .join("; ");
    let html = login_page.text().await.unwrap();
    let action = html
        .split("<form")
        .find(|form| form.contains("kc-form-login"))
        .and_then(|form| form.split_once("action=\""))
        .and_then(|(_, value)| value.split_once('"'))
        .map(|(value, _)| value.replace("&amp;", "&"))
        .expect("Keycloak login form");
    assert!(action.starts_with(&issuer));
    let login = http
        .post(action)
        .header(reqwest::header::COOKIE, cookies)
        .form(&[("username", "demo"), ("password", "p1-demo-password")])
        .send()
        .await
        .unwrap();
    assert!(login.status().is_redirection(), "{}", login.status());
    let redirect =
        reqwest::Url::parse(login.headers()[reqwest::header::LOCATION].to_str().unwrap()).unwrap();
    let values: std::collections::BTreeMap<_, _> = redirect.query_pairs().into_owned().collect();
    let identity = service
        .exchange(pending, values["state"].clone(), values["code"].clone())
        .await
        .unwrap();
    assert_eq!(identity.issuer, issuer);
    assert!(!identity.subject.is_empty());
    assert_eq!(
        identity.verified_email.as_deref(),
        Some("demo@example.test")
    );
}
