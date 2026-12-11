fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protobuf = prost_build::Config::new();
    #[cfg(windows)]
    let protobuf = {
        let mut config = protobuf;
        config.protoc_executable(protoc_bin_vendored_win32::protoc_bin_path());
        config
    };
    tonic_prost_build::configure().compile_with_config(
        protobuf,
        &["proto/inventory.proto"],
        &["proto"],
    )?;
    Ok(())
}
