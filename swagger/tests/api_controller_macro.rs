#![allow(dead_code)]
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};

#[swagger::api_dto]
#[derive(Debug, Serialize, Deserialize)]
struct TokenResponseDto {
    #[api_property]
    access_token: String,
}

struct AuthController;

#[swagger::api_controller("auth")]
#[ApiTags("auth")]
#[nest::Controller("auth")]
impl AuthController {
    #[Post("login/:mode")]
    #[ApiOperation(summary = "Login")]
    #[ApiParam(name = "mode", type_ = String, enum_ = ["json", "cookie"])]
    #[ApiOkResponse(description = "OK", type_ = TokenResponseDto)]
    fn login(&self) {}

    #[Get("check")]
    #[ApiBearerAuth]
    #[ApiOkResponse(description = "OK")]
    fn check(&self) {}
}

#[test]
fn api_controller_collects_nest_style_swagger_decorators() {
    let controller = AuthController::swagger_controller();
    assert_eq!(controller.base_path, "/auth");
    assert_eq!(controller.tags, vec!["auth"]);
    assert_eq!(controller.routes.len(), 2);

    let document = swagger::SwaggerScanner::new().scanApplication([controller]);
    assert_eq!(
        document["paths"]["/auth/login/{mode}"]["post"]["summary"].as_str(),
        Some("Login")
    );
    assert_eq!(
        document["paths"]["/auth/login/{mode}"]["post"]["responses"]["200"]["description"].as_str(),
        Some("OK")
    );
    assert_eq!(
        document["paths"]["/auth/login/{mode}"]["post"]["parameters"][0]["schema"]["enum"][0]
            .as_str(),
        Some("json")
    );
    assert_eq!(
        document["paths"]["/auth/login/{mode}"]["post"]["parameters"][0]["schema"]["type"].as_str(),
        Some("string")
    );
    assert!(
        document["paths"]["/auth/login/{mode}"]["post"]["parameters"][0]
            .get("enum")
            .is_none()
    );
    assert!(document["paths"]["/auth/check"]["get"]["security"].is_array());
}
