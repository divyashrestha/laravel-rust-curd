use laravel::config::filesystems::{Filesystems, S3Disk};
use laravel::config::{self, Env};

#[config::section]
pub fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    // S3/MinIO disk for media uploads
    filesystems.add_disk(
        "media",
        S3Disk::new(
            env.get::<String>("AWS_BUCKET")
                .unwrap_or_else(|| "laravel-media".to_string()),
            env.get::<String>("AWS_DEFAULT_REGION")
                .unwrap_or_else(|| "us-east-1".to_string()),
        )
        .credentials(
            env.get::<String>("AWS_ACCESS_KEY_ID").unwrap_or_default(),
            env.get::<String>("AWS_SECRET_ACCESS_KEY").unwrap_or_default(),
        )
        .endpoint(
            env.get::<String>("AWS_ENDPOINT")
                .unwrap_or_else(|| "http://localhost:9000".to_string()),
        )
        .path_style()
        .public_url(
            env.get::<String>("AWS_URL")
                .unwrap_or_else(|| "http://localhost:9000/laravel-media".to_string()),
        ),
    );

    filesystems
}
