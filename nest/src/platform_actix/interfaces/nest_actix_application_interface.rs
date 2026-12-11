//! Port path for upstream `packages/platform-fastify/interfaces/nest-fastify-application.interface.ts`.

use super::{
    ActixCorsOptions, ActixInjectOptions, ActixInjectResponse, ActixPluginName,
    ActixRegisterOptions, ActixStaticOptions, ActixViewOptions, NestActixBodyParserOptions,
};

pub trait NestActixApplication<TServer = String> {
    type HttpAdapter;
    type RegisterOutput;
    type ListenOutput;

    fn get_http_adapter(&self) -> &Self::HttpAdapter;

    fn register(
        &mut self,
        plugin: ActixPluginName,
        opts: Option<ActixRegisterOptions>,
    ) -> Self::RegisterOutput;

    fn use_body_parser(
        &mut self,
        content_type: &str,
        options: Option<NestActixBodyParserOptions>,
        parser: Option<&str>,
    ) -> &mut Self;

    fn use_static_assets(&mut self, options: ActixStaticOptions) -> &mut Self;

    fn enable_cors(&mut self, options: Option<ActixCorsOptions>);

    fn set_view_engine(&mut self, options: ActixViewOptions) -> &mut Self;

    fn inject(&self, opts: Option<ActixInjectOptions>) -> ActixInjectResponse;

    fn listen(&mut self, server: TServer) -> Self::ListenOutput;
}
