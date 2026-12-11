use jwt::{
    GetSecretKeyResult, JWT_MODULE_OPTIONS, JwtModule, JwtModuleOptions, JwtSecretRequestType,
    JwtService, JwtServiceError, JwtSignOptions, createJwtProvider,
};
use serde_json::json;

fn provider(
    request_type: JwtSecretRequestType,
    _token_or_payload: &serde_json::Value,
    _options: Option<&jwt::interfaces::jwt_module_options_interface::JwtRuntimeOptions>,
) -> GetSecretKeyResult {
    match request_type {
        JwtSecretRequestType::SIGN => "sign_secret".into(),
        JwtSecretRequestType::VERIFY => "verify_secret".into(),
    }
}

#[test]
fn create_jwt_provider_uses_options_token() {
    let providers = createJwtProvider(JwtModuleOptions::default());
    assert_eq!(providers[0].provide, JWT_MODULE_OPTIONS);
}

#[test]
fn module_register_exports_jwt_service() {
    let module = JwtModule::register(JwtModuleOptions {
        global: true,
        ..Default::default()
    });
    assert!(module.global);
    assert_eq!(module.exports, vec!["JwtService"]);
    assert!(module.jwt_options().is_some());
}

#[test]
fn signs_and_verifies_with_config_secret() {
    let service = JwtService::new(JwtModuleOptions {
        secret: Some("default_secret".into()),
        ..Default::default()
    });

    let token = service.sign(json!({ "foo": "bar" }), None).unwrap();
    let claims: serde_json::Value = service.verify(&token, None).unwrap();

    assert_eq!(claims["foo"], "bar");
}

#[test]
fn secret_or_key_provider_gets_request_type() {
    fn shared_provider(
        _request_type: JwtSecretRequestType,
        _token_or_payload: &serde_json::Value,
        _options: Option<&jwt::interfaces::jwt_module_options_interface::JwtRuntimeOptions>,
    ) -> GetSecretKeyResult {
        "shared_secret".into()
    }

    let service = JwtService::new(JwtModuleOptions {
        secretOrKeyProvider: Some(shared_provider),
        ..Default::default()
    });

    let token = service.sign(json!({ "foo": "bar" }), None).unwrap();
    let claims: serde_json::Value = service.verify(&token, None).unwrap();

    assert_eq!(claims["foo"], "bar");

    let sign_only_service = JwtService::new(JwtModuleOptions {
        secretOrKeyProvider: Some(provider),
        ..Default::default()
    });
    let verify_only_service = JwtService::new(JwtModuleOptions {
        secret: Some("verify_secret".into()),
        ..Default::default()
    });

    let sign_token = sign_only_service
        .sign(json!({ "foo": "bar" }), None)
        .unwrap();
    let sign_claims: serde_json::Value = JwtService::default().decode(&sign_token).unwrap();
    assert_eq!(sign_claims["foo"], "bar");

    let verify_token = verify_only_service
        .sign(json!({ "foo": "bar" }), None)
        .unwrap();
    let verify_service = JwtService::new(JwtModuleOptions {
        secretOrKeyProvider: Some(provider),
        ..Default::default()
    });
    let verify_claims: serde_json::Value = verify_service.verify(&verify_token, None).unwrap();
    assert_eq!(verify_claims["foo"], "bar");
}

#[test]
fn secret_or_private_key_overrides_and_is_deprecated_compat() {
    let service = JwtService::new(JwtModuleOptions {
        secret: Some("default_secret".into()),
        secretOrPrivateKey: Some("deprecated_key".into()),
        ..Default::default()
    });

    let token = service.sign(json!({ "foo": "bar" }), None).unwrap();
    let claims: serde_json::Value = service.verify(&token, None).unwrap();

    assert_eq!(claims["foo"], "bar");
}

#[test]
fn string_payload_rejects_registered_sign_options() {
    let service = JwtService::new(JwtModuleOptions {
        secret: Some("default_secret".into()),
        signOptions: Some(JwtSignOptions {
            expiresIn: Some(60),
            ..Default::default()
        }),
        ..Default::default()
    });

    let error = service.sign("payload", None).unwrap_err();
    assert!(matches!(
        error,
        JwtServiceError::PayloadStringWithSignOptions(options) if options == "expiresIn"
    ));
}

#[test]
fn decode_does_not_verify_signature() {
    let service = JwtService::new(JwtModuleOptions {
        secret: Some("default_secret".into()),
        ..Default::default()
    });

    let token = service.sign(json!({ "foo": "bar" }), None).unwrap();
    let claims: serde_json::Value = service.decode(&token).unwrap();

    assert_eq!(claims["foo"], "bar");
}
