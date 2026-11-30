use dasobjectstore_daemon::{
    custody_activation_marker_path_for_state_dir, DaemonRuntimeConfig,
    CUSTODY_ACTIVATION_MARKER_FILE_NAME, DEFAULT_DAEMON_GROUP, DEFAULT_DAEMON_SERVICE_USER,
    LINUX_DAEMON_CONFIG_PATH, LINUX_DAEMON_LOG_DIR, LINUX_DAEMON_RUNTIME_DIR,
    LINUX_DAEMON_STATE_DIR,
};

const SERVICE: &str = include_str!("../../../packaging/linux/systemd/dasobjectstored.service");
const WEB_SERVICE: &str =
    include_str!("../../../packaging/linux/systemd/dasobjectstore-server.service");
const AUTHORITY_RETIREMENT_SERVICE: &str =
    include_str!("../../../packaging/linux/systemd/dasobjectstore-authority-retirement.service");
const S3_GATEWAY_SERVICE: &str =
    include_str!("../../../packaging/linux/systemd/dasobjectstore-s3-gateway.service");
const CUSTODY_SERVICE_TEMPLATE: &str =
    include_str!("../../../packaging/linux/systemd/dasobjectstore-custody-garage.service.template");
const CUSTODY_COMPOSE_TEMPLATE: &str =
    include_str!("../../../packaging/linux/templates/custody-garage.compose.yml.template");
const CUSTODY_CREDENTIAL_TEMPLATE: &str = include_str!(
    "../../../packaging/linux/systemd/dasobjectstored-custody-credentials.conf.template"
);
const CUSTODY_REVIEW_ASSET_STAGER: &str =
    include_str!("../../../packaging/custody-review-assets.sh");
const CONTROL_SLICE: &str =
    include_str!("../../../packaging/linux/systemd/dasobjectstore-control.slice");
const STORAGE_SLICE: &str =
    include_str!("../../../packaging/linux/systemd/dasobjectstore-storage.slice");
const SYSUSERS: &str = include_str!("../../../packaging/linux/sysusers.d/dasobjectstore.conf");
const TMPFILES: &str = include_str!("../../../packaging/linux/tmpfiles.d/dasobjectstore.conf");
const DAEMON_CONFIG: &str = include_str!("../../../packaging/linux/etc/dasobjectstore/daemon.json");
const S3_GATEWAY_CONFIG: &str =
    include_str!("../../../packaging/linux/etc/dasobjectstore/s3-gateway.json");
const WEB_CONFIG: &str = include_str!("../../../packaging/linux/opt/dasobjectstore/config.json");
const MONAS_CONFIG_MIGRATION: &str = include_str!(
    "../../../packaging/linux/usr/libexec/dasobjectstore/migrate-monas-integrated-config"
);
const MONAS_ROOT_TRAVERSAL: &str = include_str!(
    "../../../packaging/linux/usr/libexec/dasobjectstore/prepare-monas-managed-root-traversal"
);
const MONAS_ACCESS_BOUNDARY: &str = include_str!(
    "../../../packaging/linux/usr/libexec/dasobjectstore/manage-monas-access-boundary"
);
const EXTERNAL_MOUNT_POLICY: &str = include_str!(
    "../../../packaging/linux/usr/libexec/dasobjectstore/configure-external-mount-policy"
);
const RESTART_RUNNING_SERVICES: &str =
    include_str!("../../../packaging/linux/usr/libexec/dasobjectstore/restart-running-services");
const REPORTING_WRAPPER: &str =
    include_str!("../../../packaging/reporting/gnostikon-workflow-control");
const BUILD_DEB: &str = include_str!("../../../packaging/debian/build-deb.sh");
const BUILD_RPM: &str = include_str!("../../../packaging/rpm/build-rpm.sh");
const BUILD_REMOTE_DEB: &str = include_str!("../../../packaging/debian/build-remote-deb.sh");
const BUILD_REMOTE_RPM: &str = include_str!("../../../packaging/rpm/build-remote-rpm.sh");
const PACKAGE_ASSET_VALIDATOR: &str =
    include_str!("../../../packaging/debian/validate-package-assets.sh");
const PINNED_MNEMOSYNE_SOURCES: &str =
    include_str!("../../../packaging/pinned-mnemosyne-package-sources.sh");
const PACKAGE_AUTH_GUARD: &str =
    include_str!("../../../packaging/validate-package-auth-content.sh");
const PREPARE_WEB_DIST: &str = include_str!("../../../packaging/web/prepare-web-dist.sh");
const LOCAL_DOCKER: &str = include_str!("../../../deploy/local-docker/local.sh");
const LOCAL_DOCKERFILE: &str = include_str!("../../../deploy/local-docker/Dockerfile");
const WORKSPACE_MANIFEST: &str = include_str!("../../../Cargo.toml");
const WORKSPACE_LOCK: &str = include_str!("../../../Cargo.lock");
const MACOS_USER_SERVICE: &str = include_str!("../../../deploy/macos/user-service.sh");
const RELEASE_READINESS: &str =
    include_str!("../../../deploy/acceptance/verify-release-readiness.sh");
const POSTINST: &str = include_str!("../../../packaging/debian/postinst");
const PRERM: &str = include_str!("../../../packaging/debian/prerm");
const POSTRM: &str = include_str!("../../../packaging/debian/postrm");
const MAKEFILE: &str = include_str!("../../../Makefile");
const DEBIAN_RUNTIME_DEPENDENCIES: &str =
    "Depends: ca-certificates, openssh-client, acl, mergerfs, nfs-kernel-server, python3, quota, smartmontools, udisks2, docker.io | docker-ce, docker-buildx | docker-buildx-plugin";
const DEBIAN_REMOTE_TRANSITION: [&str; 3] = [
    "Provides: dasobjectstore-remote",
    "Conflicts: dasobjectstore-remote",
    "Replaces: dasobjectstore-remote",
];

#[test]
fn workspace_pins_one_prosopikon_type_identity() {
    const REVISION: &str = "81226cd872290247404ba8f695addf011fd47879";
    let manifest_pin =
        format!("git = \"https://github.com/sagrudd/prosopikon.git\", rev = \"{REVISION}\"");
    assert_eq!(WORKSPACE_MANIFEST.matches(&manifest_pin).count(), 2);

    let locked_source = format!(
        "source = \"git+https://github.com/sagrudd/prosopikon.git?rev={REVISION}#{REVISION}\""
    );
    assert_eq!(WORKSPACE_LOCK.matches(&locked_source).count(), 2);
    assert_eq!(
        WORKSPACE_LOCK
            .lines()
            .filter(|line| line.contains("git+https://github.com/sagrudd/prosopikon.git"))
            .count(),
        2,
        "prosopikon-core and prosopikon-yew must resolve from one revision"
    );
    assert!(!WORKSPACE_LOCK.contains("e9d3dd75d79c63e3b68689eb7141c79294cf1305"));
}

#[test]
fn workspace_pins_the_qualified_current_pistis_source() {
    const PISTIS_REVISION: &str = "b01d6af73d19bd5b36ba75a2e23acf03ee04eda2";
    assert_contains(
        WORKSPACE_MANIFEST,
        &format!(
            "pistis-canonical = {{ git = \"https://github.com/sagrudd/pistis.git\", rev = \"{PISTIS_REVISION}\", version = \"=0.1.1\" }}"
        ),
    );

    let locked_canonical_crate = format!(
        "name = \"pistis-canonical\"\nversion = \"0.1.1\"\nsource = \"git+https://github.com/sagrudd/pistis.git?rev={PISTIS_REVISION}#{PISTIS_REVISION}\""
    );
    assert_contains(WORKSPACE_LOCK, &locked_canonical_crate);
    assert!(!WORKSPACE_MANIFEST.contains("14e481497d3838d3310df3b0a21232f5d01d6f9f"));
    assert!(!WORKSPACE_LOCK.contains("14e481497d3838d3310df3b0a21232f5d01d6f9f"));
}

#[test]
fn package_builders_pin_the_selected_proxenos_and_thesaurophylax_closure() {
    const PROXENOS_VERSION: &str = "0.70.4";
    const PROXENOS_REVISION: &str = "d0715fb32cdc0bd77590e7b3edcdef03778a897e";
    const THESAUROPHYLAX_VERSION: &str = "0.86.1";
    const THESAUROPHYLAX_REVISION: &str = "ad40c6d2cf1f9fbb9507c4ee687132c783e92889";

    assert_contains(
        WORKSPACE_MANIFEST,
        &format!(
            "proxenos = {{ version = \"={PROXENOS_VERSION}\", git = \"https://github.com/sagrudd/proxenos.git\", rev = \"{PROXENOS_REVISION}\" }}"
        ),
    );
    assert_locked_git_package(
        "proxenos",
        PROXENOS_VERSION,
        "https://github.com/sagrudd/proxenos.git",
        PROXENOS_REVISION,
    );
    for package in [
        "thesaurophylax-api",
        "thesaurophylax-core",
        "thesaurophylax-policy",
        "thesaurophylax-store",
    ] {
        assert_locked_git_package(
            package,
            THESAUROPHYLAX_VERSION,
            "https://github.com/sagrudd/thesaurophylax.git",
            THESAUROPHYLAX_REVISION,
        );
    }
    assert_not_contains(WORKSPACE_LOCK, "27b587001742d9e345eb94c2a6fc7ae9b8450acc");
    assert_not_contains(WORKSPACE_LOCK, "544e657a71997b92e7f0e4d1984bf4300f5dbfda");
    assert_contains(PINNED_MNEMOSYNE_SOURCES, "das_require_locked_git_package");
    for builder in [BUILD_DEB, BUILD_RPM, BUILD_REMOTE_DEB, BUILD_REMOTE_RPM] {
        assert_contains(builder, "cargo build --release --locked");
        assert_contains(builder, "das_package_configure_pinned_mnemosyne_sources");
    }
}

#[test]
fn workspace_lock_uses_h2_version_patched_for_empty_data_frame_advisory() {
    let h2 = locked_package("h2");
    let version = h2
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('\"'))
        .expect("locked h2 version");
    let parts = version
        .split('.')
        .map(|part| part.parse::<u64>().expect("numeric h2 version component"))
        .collect::<Vec<_>>();
    assert_eq!(parts.len(), 3, "expected a stable semantic h2 version");
    assert!(
        (parts[0], parts[1], parts[2]) >= (0, 4, 16),
        "h2 {version} predates the empty DATA frame fix in 0.4.16"
    );
}

fn assert_locked_git_package(name: &str, version: &str, repository: &str, revision: &str) {
    let package = locked_package(name);
    assert_contains(package, &format!("version = \"{version}\""));
    assert_contains(
        package,
        &format!("source = \"git+{repository}?rev={revision}#{revision}\""),
    );
}

fn locked_package(name: &str) -> &str {
    WORKSPACE_LOCK
        .split("[[package]]")
        .find(|package| {
            package
                .lines()
                .any(|line| line == format!("name = \"{name}\""))
        })
        .unwrap_or_else(|| panic!("Cargo.lock must contain {name}"))
}

#[test]
fn package_daemon_config_matches_runtime_defaults() {
    let config: DaemonRuntimeConfig =
        serde_json::from_str(DAEMON_CONFIG).expect("daemon config parses");

    assert_eq!(config, DaemonRuntimeConfig::linux_packaged());
    assert!(config.telemetry.enabled);
    assert_eq!(config.telemetry.cadence_seconds, 30);
    config.validate().expect("packaged config is valid");
}

#[test]
fn custody_review_assets_are_packaged_only_as_inert_documentation() {
    assert!(!DaemonRuntimeConfig::linux_packaged().custody.enabled);
    assert_eq!(
        custody_activation_marker_path_for_state_dir(LINUX_DAEMON_STATE_DIR),
        std::path::Path::new(LINUX_DAEMON_STATE_DIR).join(CUSTODY_ACTIVATION_MARKER_FILE_NAME),
        "the activation marker has one fixed packaged location, never a config-selected path"
    );
    assert_contains(CUSTODY_SERVICE_TEMPLATE, "dasobjectstore-custody");
    assert_contains(CUSTODY_SERVICE_TEMPLATE, "garage-custody");
    assert_not_contains(CUSTODY_SERVICE_TEMPLATE, "[Install]");
    assert_contains(CUSTODY_COMPOSE_TEMPLATE, "name: dasobjectstore-custody");
    assert_contains(CUSTODY_COMPOSE_TEMPLATE, "garage-custody");
    assert_contains(CUSTODY_COMPOSE_TEMPLATE, "127.0.0.1:3901:3900");
    assert_contains(CUSTODY_CREDENTIAL_TEMPLATE, "LoadCredentialEncrypted");
    assert_contains(
        CUSTODY_CREDENTIAL_TEMPLATE,
        "LoadCredentialEncrypted=<opaque-provisioner-plan-name>",
    );
    for required_provisioner_field in [
        "version=1",
        "role=provisioner",
        "store_id",
        "configuration_sha256",
        "provisioner_identity",
        "writer_access_key_id",
        "writer_secret_access_key",
        "reader_access_key_id",
        "reader_secret_access_key",
    ] {
        assert_contains(CUSTODY_CREDENTIAL_TEMPLATE, required_provisioner_field);
    }
    assert_contains(
        CUSTODY_CREDENTIAL_TEMPLATE,
        "LoadCredentialEncrypted=<opaque-writer-name>",
    );
    assert_contains(
        CUSTODY_CREDENTIAL_TEMPLATE,
        "LoadCredentialEncrypted=<opaque-reader-name>",
    );
    assert_not_contains(CUSTODY_CREDENTIAL_TEMPLATE, "\nEnvironment=");
    assert_not_contains(CUSTODY_CREDENTIAL_TEMPLATE, "\nEnvironmentFile=");

    assert_contains(
        CUSTODY_REVIEW_ASSET_STAGER,
        "CUSTODY_REVIEW_DOC_RELATIVE_DIR=\"usr/share/doc/dasobjectstore/custody-review\"",
    );
    assert_contains(
        CUSTODY_REVIEW_ASSET_STAGER,
        "refusing to stage custody review assets",
    );
    assert_contains(
        CUSTODY_REVIEW_ASSET_STAGER,
        "refusing to stage custody review assets through a symlinked payload root",
    );
    assert_contains(
        CUSTODY_REVIEW_ASSET_STAGER,
        "refusing to stage custody review assets through a symlinked destination asset",
    );
    for build in [BUILD_DEB, BUILD_RPM] {
        assert_contains(build, "packaging/custody-review-assets.sh");
        assert_not_contains(
            build,
            "lib/systemd/system/dasobjectstore-custody-garage.service",
        );
        assert_not_contains(build, "etc/systemd/system/dasobjectstored.service.d");
        assert_not_contains(build, CUSTODY_ACTIVATION_MARKER_FILE_NAME);
    }
    assert_contains(BUILD_DEB, "das_stage_custody_review_assets \"$build_root\"");
    assert_contains(
        BUILD_RPM,
        "das_stage_custody_review_assets \"$payload_root\"",
    );
    assert_contains(
        BUILD_RPM,
        "%doc /usr/share/doc/dasobjectstore/custody-review",
    );

    let root = std::env::temp_dir().join(format!(
        "dasobjectstore-custody-review-assets-{}-{}",
        std::process::id(),
        unique_suffix()
    ));
    std::fs::create_dir_all(&root).expect("create package payload fixture");
    let stager = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packaging/custody-review-assets.sh");
    let output = std::process::Command::new("bash")
        .arg(&stager)
        .arg(&root)
        .output()
        .expect("stage inert custody review assets");
    assert!(
        output.status.success(),
        "custody review staging failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let review = root.join("usr/share/doc/dasobjectstore/custody-review");
    let mut entries = std::fs::read_dir(&review)
        .expect("review-only documentation directory")
        .map(|entry| {
            entry
                .expect("review documentation entry")
                .file_name()
                .into_string()
                .expect("UTF-8 documentation name")
        })
        .collect::<Vec<_>>();
    entries.sort();
    assert_eq!(
        entries,
        vec![
            "README.rst",
            "custody-garage.compose.yml.template",
            "dasobjectstore-custody-garage.service.template",
            "dasobjectstored-custody-credentials.conf.template",
        ]
    );
    for asset in &entries {
        let metadata = std::fs::metadata(review.join(asset)).expect("review asset metadata");
        assert!(
            metadata.is_file(),
            "review asset must be a regular file: {asset}"
        );
        #[cfg(unix)]
        assert_eq!(
            std::os::unix::fs::PermissionsExt::mode(&metadata.permissions()) & 0o777,
            0o644,
            "review asset must be world-readable documentation: {asset}"
        );
    }
    for forbidden in [
        "etc/dasobjectstore/custody-garage.compose.yml",
        "etc/dasobjectstore/custody-garage.toml",
        "etc/systemd/system/dasobjectstored.service.d",
        "lib/systemd/system/dasobjectstore-custody-garage.service",
        "usr/lib/systemd/system/dasobjectstore-custody-garage.service",
        "var/lib/dasobjectstore/custody-activation.json",
        "var/lib/dasobjectstore/custody-garage",
        "srv/dasobjectstore/custody",
    ] {
        assert!(
            !root.join(forbidden).exists(),
            "inert package staging must not create `{forbidden}`"
        );
    }
    let credential_template =
        std::fs::read_to_string(review.join("dasobjectstored-custody-credentials.conf.template"))
            .expect("read staged credential template");
    assert!(
        credential_template.lines().all(|line| {
            let trimmed = line.trim();
            trimmed.is_empty() || trimmed.starts_with('#') || trimmed == "[Service]"
        }),
        "the packaged credential template must contain no active credential directive"
    );
    for script in [POSTINST, PRERM, POSTRM, BUILD_RPM] {
        assert_no_automatic_unit_activation(script, "dasobjectstore-custody-garage.service");
        assert_not_contains(script, "dasobjectstored-custody-credentials.conf.template");
        assert_not_contains(script, "custody-activation.json");
    }
    #[cfg(unix)]
    {
        let assert_symlink_rejected =
            |label: &str, relative_path: &str, destination_is_file: bool| {
                let payload = root.join(format!("rejection-{label}"));
                let escape = root.join(format!("escape-{label}"));
                std::fs::create_dir_all(&payload).expect("create guarded payload fixture");
                std::fs::create_dir_all(&escape).expect("create symlink escape fixture");
                let sentinel = escape.join("sentinel");
                std::fs::write(&sentinel, b"must-remain-unmodified")
                    .expect("write symlink escape sentinel");

                let destination = payload.join(relative_path);
                std::fs::create_dir_all(
                    destination
                        .parent()
                        .expect("guarded destination has a parent"),
                )
                .expect("create guarded destination parent");
                if destination_is_file {
                    std::os::unix::fs::symlink(&sentinel, &destination)
                        .expect("create destination-asset symlink");
                } else {
                    std::os::unix::fs::symlink(&escape, &destination)
                        .expect("create destination-component symlink");
                }

                let rejected = std::process::Command::new("bash")
                    .arg(&stager)
                    .arg(&payload)
                    .output()
                    .expect("reject symlinked custody review destination");
                assert!(
                    !rejected.status.success(),
                    "stager must refuse symlinked custody review destination `{relative_path}`"
                );
                assert_eq!(
                    std::fs::read(&sentinel).expect("read symlink escape sentinel"),
                    b"must-remain-unmodified",
                    "stager must not write through `{relative_path}`"
                );
                let mut escaped_entries = std::fs::read_dir(&escape)
                    .expect("read symlink escape fixture")
                    .map(|entry| {
                        entry
                            .expect("symlink escape entry")
                            .file_name()
                            .into_string()
                            .expect("UTF-8 symlink escape entry")
                    })
                    .collect::<Vec<_>>();
                escaped_entries.sort();
                assert_eq!(
                    escaped_entries,
                    vec!["sentinel"],
                    "stager must refuse before affecting escape path `{relative_path}`"
                );
            };

        for component in [
            "usr",
            "usr/share",
            "usr/share/doc",
            "usr/share/doc/dasobjectstore",
            "usr/share/doc/dasobjectstore/custody-review",
        ] {
            let label = component.replace('/', "-");
            assert_symlink_rejected(&label, component, false);
        }
        for asset in [
            "README.rst",
            "custody-garage.compose.yml.template",
            "dasobjectstore-custody-garage.service.template",
            "dasobjectstored-custody-credentials.conf.template",
        ] {
            let relative_path = format!("usr/share/doc/dasobjectstore/custody-review/{asset}");
            assert_symlink_rejected(asset, &relative_path, true);
        }

        let link = root.with_extension("symlink");
        std::os::unix::fs::symlink(&root, &link).expect("create payload-root symlink");
        let rejected = std::process::Command::new("bash")
            .arg(&stager)
            .arg(&link)
            .output()
            .expect("reject symlinked package payload root");
        assert!(
            !rejected.status.success(),
            "stager must refuse a symlinked payload root"
        );
        std::fs::remove_file(link).expect("remove payload-root symlink");
    }
    std::fs::remove_dir_all(root).expect("remove package payload fixture");
}

#[test]
fn packaged_web_config_declares_disabled_production_mtls_listener() {
    let config: serde_json::Value = serde_json::from_str(WEB_CONFIG).expect("Web config parses");
    assert_eq!(config["authentication"]["authority"], "monas");
    assert_ne!(config["authentication"]["authority"], "local_user");
    let mtls = &config["application_mtls"];
    assert_eq!(mtls["enabled"], false);
    assert_eq!(mtls["bind_address"], "0.0.0.0");
    assert_eq!(mtls["https_port"], 8449);
    assert_eq!(
        mtls["client_ca_path"],
        "/etc/dasobjectstore/application-client-ca.crt"
    );
    assert_eq!(
        mtls["application_identity_registry_path"],
        "/var/lib/dasobjectstore/application-identities.json"
    );
    assert_eq!(
        mtls["application_key_registry_path"],
        "/var/lib/dasobjectstore/application-keys.json"
    );
}

#[test]
fn packages_atomic_monas_integrated_config_migration() {
    assert_contains(MONAS_CONFIG_MIGRATION, "os.replace(temporary_name, path)");
    assert_contains(MONAS_CONFIG_MIGRATION, "os.fsync(target.fileno())");
    assert_contains(MONAS_CONFIG_MIGRATION, "[\"authority\"] = \"monas\"");
    assert_contains(MONAS_CONFIG_MIGRATION, "mode=\"external_gateway\"");
    for build in [BUILD_DEB, BUILD_RPM] {
        assert_contains(build, "migrate-monas-integrated-config");
        assert_contains(build, "python3");
    }
}

#[test]
fn packages_fail_closed_monas_access_boundary() {
    for required in [
        "mnemosyne-pistis-das",
        "pre-start",
        "publish-socket",
        "retire-socket",
        "state_dir/auth",
        "srv/dasobjectstore",
        "opt/dasobjectstore/tls",
        "pistis-grants.json",
        "ss -H -xl state listening",
    ] {
        assert_contains(MONAS_ACCESS_BOUNDARY, required);
    }
    assert_not_contains(MONAS_ACCESS_BOUNDARY, "users.json");
    assert_not_contains(POSTINST, "auth/users.json");
}

#[test]
fn monas_managed_root_projection_is_read_only_and_marker_scoped() {
    assert_contains(
        MONAS_ROOT_TRAVERSAL,
        "shared_group=\"mnemosyne-pistis-das\"",
    );
    assert_contains(
        MONAS_ROOT_TRAVERSAL,
        "setfacl -m \"g:${shared_group}:${permissions},m::rwx\"",
    );
    assert_contains(
        MONAS_ROOT_TRAVERSAL,
        "setfacl -m \"g:${shared_group}:r,m::rwx\"",
    );
    assert_contains(MONAS_ROOT_TRAVERSAL, "grep -q '^role=hdd:' \"$marker\"");
    assert_not_contains(MONAS_ROOT_TRAVERSAL, "setfacl -R");
    assert_not_contains(MONAS_ROOT_TRAVERSAL, "find \"$managed_root\"");
    assert_contains(
        include_str!("../../../packaging/linux/systemd/dasobjectstore-storage-ready.service"),
        "ExecStartPre=/usr/libexec/dasobjectstore/prepare-monas-managed-root-traversal",
    );
}

#[test]
fn external_mount_policy_escapes_the_udisks_uid_placeholder_for_udev() {
    assert_contains(EXTERNAL_MOUNT_POLICY, r"uid=\$\$UID,gid=");
    assert_not_contains(EXTERNAL_MOUNT_POLICY, r"uid=\$UID,gid=");
    assert_contains(BUILD_DEB, "smartmontools");
    assert_contains(BUILD_RPM, "Requires:       smartmontools");
}

#[test]
fn packaged_s3_gateway_is_manual_and_fail_closed() {
    let config: serde_json::Value =
        serde_json::from_str(S3_GATEWAY_CONFIG).expect("S3 gateway config parses");
    assert_eq!(config["port"], 3900);
    assert_eq!(
        config["certificate_path"],
        "/opt/dasobjectstore/tls/server.crt"
    );
    assert_eq!(
        config["private_key_path"],
        "/opt/dasobjectstore/tls/server.key"
    );
    assert_contains(S3_GATEWAY_SERVICE, "Requires=dasobjectstored.service");
    assert_contains(S3_GATEWAY_SERVICE, "NoNewPrivileges=true");
    assert_not_contains(S3_GATEWAY_SERVICE, "RuntimeDirectory=dasobjectstore");
    assert_not_contains(S3_GATEWAY_SERVICE, "StateDirectory=dasobjectstore");
    assert_contains(
        S3_GATEWAY_SERVICE,
        "ExecStart=/usr/bin/dasobjectstore-s3-gateway --config /etc/dasobjectstore/s3-gateway.json",
    );
    assert_not_contains(S3_GATEWAY_SERVICE, "[Install]");
    for script in [POSTINST, PRERM, POSTRM, BUILD_RPM] {
        assert_no_automatic_unit_activation(script, "dasobjectstore-s3-gateway.service");
    }
}

#[test]
fn local_docker_private_state_and_projects_are_storage_root_scoped() {
    let script =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../deploy/local-docker/local.sh");
    let paths = |root: &str| {
        let output = std::process::Command::new("bash")
            .arg(&script)
            .arg("paths")
            .env("DASOBJECTSTORE_LOCAL_ROOT", root)
            .env("DASOBJECTSTORE_LOCAL_PROFILE", "same-profile")
            .output()
            .expect("run local Docker path projection");
        assert!(
            output.status.success(),
            "path projection failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("path projection is UTF-8")
    };
    let first = paths("/Volumes/CODEX-A/DASObjectStore");
    let second = paths("/Volumes/CODEX-B/DASObjectStore");
    assert_ne!(first, second);
    for field in ["private_root=", "stack_project=", "garage_project="] {
        let first_value = first
            .lines()
            .find(|line| line.starts_with(field))
            .expect("first projection field");
        let second_value = second
            .lines()
            .find(|line| line.starts_with(field))
            .expect("second projection field");
        assert_ne!(first_value, second_value, "{field} must be root-scoped");
    }
    assert_contains(
        LOCAL_DOCKER,
        "private config is bound to a different storage root",
    );
    assert_contains(LOCAL_DOCKER, "put-object");
    assert_contains(LOCAL_DOCKER, "head-object");
    assert_contains(LOCAL_DOCKER, "list-objects-v2");
    assert_contains(LOCAL_DOCKER, "get-object");
    assert_contains(LOCAL_DOCKER, "delete-object");
    assert_contains(LOCAL_DOCKER, "local-docker-s3-$commit.txt");
    assert_contains(LOCAL_DOCKER, "org.opencontainers.image.revision");
    assert_contains(LOCAL_DOCKERFILE, "DASOBJECTSTORE_SOURCE_COMMIT");
    assert_contains(LOCAL_DOCKERFILE, "org.opencontainers.image.revision");
}

#[test]
fn local_docker_build_fails_closed_when_the_prosopikon_pin_drifts() {
    let dependency = WORKSPACE_MANIFEST
        .lines()
        .find(|line| line.starts_with("prosopikon-core = { version = \"=0.45.1\", git = "))
        .expect("workspace Prosopikon dependency");

    assert_contains(LOCAL_DOCKERFILE, dependency);
    assert_contains(LOCAL_DOCKERFILE, "grep -Fqx");
    assert_contains(
        LOCAL_DOCKERFILE,
        r#"prosopikon-core = { version = "=0.45.1", path = "../prosopikon/crates/prosopikon-core" }"#,
    );
    assert_contains(
        LOCAL_DOCKERFILE,
        r#"! grep -Fq \
        'prosopikon-core = { version = "=0.45.1", git = "https://github.com/sagrudd/prosopikon.git"'"#,
    );
}

#[test]
fn macos_user_service_adapter_preserves_the_per_user_safety_boundary() {
    assert_contains(MACOS_USER_SERVICE, "must not run as root or through sudo");
    assert_contains(MACOS_USER_SERVICE, "refusing symlinked service plist");
    assert_contains(MACOS_USER_SERVICE, "rollback_install");
    assert_contains(MACOS_USER_SERVICE, "store user-service-plan");
    assert_contains(MACOS_USER_SERVICE, "retained state at");
    assert_contains(MACOS_USER_SERVICE, "gui/$UID_NUMBER");
}

#[test]
fn release_readiness_requires_same_commit_surrogate_evidence() {
    assert_contains(RELEASE_READINESS, "macos-launchd-$COMMIT.txt");
    assert_contains(RELEASE_READINESS, "local-docker-s3-$COMMIT.txt");
    assert_contains(RELEASE_READINESS, "ubuntu-arm64.txt");
    assert_contains(RELEASE_READINESS, "alma-arm64.txt");
    assert_contains(RELEASE_READINESS, "auth-authority-switch-mvp-$COMMIT.txt");
    assert_contains(
        RELEASE_READINESS,
        "auth_authority_switch_mvp=passed_surrogate",
    );
    assert_contains(RELEASE_READINESS, "source_commit \"$COMMIT\"");
    assert_contains(
        RELEASE_READINESS,
        "physical_das_acceptance=required_pending",
    );
    assert_contains(RELEASE_READINESS, "x86_64_package_parity=required_pending");
}

#[test]
fn package_auth_guard_rejects_development_self_signing_payloads() {
    let root = std::env::temp_dir().join(format!(
        "dasobjectstore-package-auth-{}-{}",
        std::process::id(),
        unique_suffix()
    ));
    std::fs::create_dir_all(&root).expect("create package payload fixture");
    let guard = root.join("validate-package-auth-content.sh");
    std::fs::write(&guard, PACKAGE_AUTH_GUARD).expect("write package guard fixture");

    let safe = root.join("safe");
    std::fs::create_dir_all(&safe).expect("create safe payload");
    std::fs::write(safe.join("config.json"), "{\"environment\":\"production\"}")
        .expect("write safe payload");
    let accepted = std::process::Command::new("bash")
        .arg(&guard)
        .arg(&safe)
        .output()
        .expect("run package guard for safe payload");
    assert!(
        accepted.status.success(),
        "safe package payload rejected: {}",
        String::from_utf8_lossy(&accepted.stderr)
    );

    let forbidden = root.join("forbidden");
    std::fs::create_dir_all(forbidden.join("development-self-signing"))
        .expect("create forbidden payload");
    std::fs::write(
        forbidden
            .join("development-self-signing")
            .join("issuer.conf"),
        "DASOBJECTSTORE_ENABLE_DEVELOPMENT_SELF_SIGNING=true\n",
    )
    .expect("write forbidden payload");
    let rejected = std::process::Command::new("bash")
        .arg(&guard)
        .arg(&forbidden)
        .output()
        .expect("run package guard for forbidden payload");
    assert!(
        !rejected.status.success(),
        "forbidden package payload accepted"
    );
    assert!(
        String::from_utf8_lossy(&rejected.stderr).contains("development self-signing"),
        "guard rejection did not explain the boundary: {}",
        String::from_utf8_lossy(&rejected.stderr)
    );

    let binary_marker = root.join("binary-marker");
    std::fs::create_dir_all(&binary_marker).expect("create binary marker payload");
    std::fs::write(
        binary_marker.join("dasobjectstored"),
        b"\0DASOBJECTSTORE_ENABLE_DEVELOPMENT_SELF_SIGNING=true\0",
    )
    .expect("write binary marker payload");
    let binary_rejected = std::process::Command::new("bash")
        .arg(&guard)
        .arg(&binary_marker)
        .output()
        .expect("run package guard for binary marker payload");
    assert!(
        !binary_rejected.status.success(),
        "binary package marker accepted"
    );

    let private_key = root.join("private-key");
    std::fs::create_dir_all(&private_key).expect("create private-key payload");
    std::fs::write(
        private_key.join("issuer.pem"),
        "-----BEGIN PRIVATE KEY-----\nsynthetic-test-key\n-----END PRIVATE KEY-----\n",
    )
    .expect("write private-key payload");
    let private_key_rejected = std::process::Command::new("bash")
        .arg(&guard)
        .arg(&private_key)
        .output()
        .expect("run package guard for private-key payload");
    assert!(
        !private_key_rejected.status.success(),
        "private-key PEM package payload accepted"
    );

    std::fs::remove_dir_all(root).expect("remove package auth fixture");
}

fn unique_suffix() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos()
        .to_string()
}

#[test]
fn package_web_config_exposes_appliance_listener_by_default() {
    let config: serde_json::Value =
        serde_json::from_str(WEB_CONFIG).expect("web config parses as JSON");

    assert_eq!(config["bind_address"], "0.0.0.0");
    assert_eq!(config["https_port"], 8448);
    assert_eq!(config["product_root"], "/opt/dasobjectstore");
    assert_eq!(
        config["tls"]["certificate_path"],
        "/opt/dasobjectstore/tls/server.crt"
    );
}

#[test]
fn systemd_service_uses_packaged_identity_and_paths() {
    assert_contains(SERVICE, &format!("User={DEFAULT_DAEMON_SERVICE_USER}"));
    assert_contains(SERVICE, &format!("Group={DEFAULT_DAEMON_GROUP}"));
    assert_not_contains(SERVICE, "RuntimeDirectory=dasobjectstore");
    assert_not_contains(SERVICE, "StateDirectory=dasobjectstore");
    assert_contains(SERVICE, "manage-monas-access-boundary pre-start");
    let pre = SERVICE.find("manage-monas-access-boundary pre-start").unwrap();
    let init = SERVICE.find("ExecStartPre=/usr/bin/dasobjectstored ensure-appliance-identity").unwrap();
    let publish = SERVICE.find("ExecStartPre=+/usr/libexec/dasobjectstore/manage-monas-access-boundary publish-identity").unwrap();
    let start = SERVICE.find("ExecStart=/usr/bin/dasobjectstored --config").unwrap();
    assert!(pre < init && init < publish && publish < start);
    assert_contains(SERVICE, "manage-monas-access-boundary publish-socket");
    assert_contains(SERVICE, "manage-monas-access-boundary retire-socket");
    assert_contains(SERVICE, "LogsDirectory=dasobjectstore");
    assert_contains(
        SERVICE,
        &format!("ExecStart=/usr/bin/dasobjectstored --config {LINUX_DAEMON_CONFIG_PATH}"),
    );
    assert_contains(SERVICE, LINUX_DAEMON_RUNTIME_DIR);
    assert_contains(SERVICE, LINUX_DAEMON_STATE_DIR);
    assert_contains(SERVICE, LINUX_DAEMON_LOG_DIR);
    assert_contains(SERVICE, "ProtectHome=read-only");
    assert_contains(SERVICE, "Slice=dasobjectstore-storage.slice");
    assert_not_contains(SERVICE, "CPUAccounting=");
    assert_contains(SERVICE, "MemoryAccounting=true");
    assert_contains(SERVICE, "IOAccounting=true");
}

#[test]
fn web_systemd_service_uses_packaged_config_and_identity() {
    assert_contains(WEB_SERVICE, &format!("User={DEFAULT_DAEMON_SERVICE_USER}"));
    assert_contains(WEB_SERVICE, &format!("Group={DEFAULT_DAEMON_GROUP}"));
    assert_contains(WEB_SERVICE, "SupplementaryGroups=mnemosyne-pistis-das");
    assert_contains(WEB_SERVICE, "NoNewPrivileges=false");
    assert_not_contains(WEB_SERVICE, "RuntimeDirectory=dasobjectstore");
    assert_not_contains(WEB_SERVICE, "StateDirectory=dasobjectstore");
    assert_contains(
        WEB_SERVICE,
        "ExecStart=/usr/bin/dasobjectstore-server --config /opt/dasobjectstore/config.json --generate-missing-tls",
    );
    assert_contains(
        WEB_SERVICE,
        "ExecStartPost=/usr/libexec/dasobjectstore/manage-monas-access-boundary publish-plugin-socket",
    );
    assert_contains(WEB_SERVICE, "Requires=dasobjectstored.service");
    assert_contains(WEB_SERVICE, "Slice=dasobjectstore-control.slice");
    assert_contains(WEB_SERVICE, "OOMScoreAdjust=-250");
    assert_contains(WEB_SERVICE, "ReadWritePaths=/run/dasobjectstore /var/lib/dasobjectstore /var/log/dasobjectstore /opt/dasobjectstore");
}

#[test]
fn systemd_resource_domains_protect_control_plane_from_storage_work() {
    assert_contains(CONTROL_SLICE, "CPUWeight=200");
    assert_contains(CONTROL_SLICE, "IOWeight=200");
    assert_contains(CONTROL_SLICE, "MemoryLow=256M");
    assert_contains(STORAGE_SLICE, "CPUWeight=80");
    assert_contains(STORAGE_SLICE, "IOWeight=80");
    assert_contains(STORAGE_SLICE, "MemoryHigh=75%");
}

#[test]
fn package_removal_stops_units_without_deleting_managed_state() {
    assert_contains(PRERM, "remove|deconfigure");
    assert_contains(PRERM, "upgrade|failed-upgrade");
    assert_contains(PRERM, "systemctl disable --now");
    assert_contains(POSTRM, "systemctl daemon-reload");
    assert_contains(POSTRM, "package removal is never that");
    assert!(!PRERM.contains("rm -rf"));
    assert!(!POSTRM.contains("rm -rf"));
    assert_contains(BUILD_RPM, "%preun");
    assert_contains(BUILD_RPM, "%postun");
    assert_contains(BUILD_RPM, "RPM removal never authorizes data");
}

#[test]
fn sysusers_declares_packaged_service_identity() {
    assert_contains(SYSUSERS, &format!("u {DEFAULT_DAEMON_SERVICE_USER} "));
    assert!(
        SYSUSERS
            .lines()
            .any(|line| line == format!("g {DEFAULT_DAEMON_GROUP} -")),
        "the daemon group declaration must use systemd-sysusers' three-field group syntax"
    );
    assert_contains(SYSUSERS, "g mnemosyne-pistis-das -");
    assert!(
        SYSUSERS
            .lines()
            .any(|line| line == "g dasobjectstore-admin -"),
        "the administrator group declaration must use systemd-sysusers' three-field group syntax"
    );
}

#[test]
fn tmpfiles_declares_daemon_runtime_and_state_directories() {
    assert_contains(
        TMPFILES,
        &format!("d {LINUX_DAEMON_RUNTIME_DIR} 0750 {DEFAULT_DAEMON_SERVICE_USER} mnemosyne-pistis-das -"),
    );
    assert_contains(
        TMPFILES,
        &format!(
            "d {LINUX_DAEMON_STATE_DIR} 0750 {DEFAULT_DAEMON_SERVICE_USER} mnemosyne-pistis-das -"
        ),
    );
    assert_contains(
        TMPFILES,
        &format!("d {LINUX_DAEMON_STATE_DIR}/report-rebuild 0750 {DEFAULT_DAEMON_SERVICE_USER} {DEFAULT_DAEMON_GROUP} -"),
    );
    assert_contains(
        TMPFILES,
        &format!(
            "d {LINUX_DAEMON_STATE_DIR}/telemetry 0750 {DEFAULT_DAEMON_SERVICE_USER} {DEFAULT_DAEMON_GROUP} -"
        ),
    );
    assert_contains(
        TMPFILES,
        &format!(
            "d {LINUX_DAEMON_LOG_DIR} 0750 {DEFAULT_DAEMON_SERVICE_USER} {DEFAULT_DAEMON_GROUP} -"
        ),
    );
    assert_contains(
        TMPFILES,
        &format!("d /opt/dasobjectstore 0750 root {DEFAULT_DAEMON_GROUP} -"),
    );
    assert_contains(
        TMPFILES,
        &format!(
            "d /opt/dasobjectstore/tls 0750 {DEFAULT_DAEMON_SERVICE_USER} {DEFAULT_DAEMON_GROUP} -"
        ),
    );
}

#[test]
fn monas_boundary_publishes_the_stable_appliance_identity() {
    assert_contains(MONAS_ACCESS_BOUNDARY, "appliance-identity.json");
    assert_contains(MONAS_ACCESS_BOUNDARY, "publish-identity");
    assert_contains(MONAS_ACCESS_BOUNDARY, "publish_appliance_identity");
}

#[test]
fn package_excludes_retired_local_human_authority() {
    assert_not_contains(BUILD_DEB, "etc/pam.d");
    assert_not_contains(BUILD_DEB, "dasobjectstore-local-auth-helper");
    assert_not_contains(BUILD_DEB, "dasobjectstore-auth-migrate");
    assert_contains(BUILD_DEB, DEBIAN_RUNTIME_DEPENDENCIES);
    for marker in DEBIAN_REMOTE_TRANSITION {
        assert_contains(BUILD_DEB, marker);
    }
    assert_contains(BUILD_DEB, "Recommends: awscli");
    assert_contains(BUILD_DEB, "X-DASObjectStore-Build-Depends:");
    assert_contains(BUILD_DEB, "docker-buildx");
    assert_contains(BUILD_DEB, "sudo apt-get install clang libclang-dev");
    assert_not_contains(BUILD_RPM, "etc/pam.d");
    assert_not_contains(BUILD_RPM, "dasobjectstore-local-auth-helper");
    assert_not_contains(BUILD_RPM, "dasobjectstore-auth-migrate");
    assert_contains(BUILD_RPM, "%global debug_package %{nil}");
    assert_contains(BUILD_RPM, "BuildRequires:  clang");
    assert_contains(BUILD_RPM, "BuildRequires:  clang-devel");
    assert_not_contains(BUILD_RPM, "pam-devel");
    assert_not_contains(BUILD_RPM, "Requires:       pam");
    assert_contains(BUILD_RPM, "Requires:       /usr/bin/docker");
    assert_contains(BUILD_RPM, "Requires:       docker-buildx-plugin");
    assert_contains(BUILD_RPM, "sudo dnf install cargo rust clang clang-devel");
}

#[test]
fn package_owns_fixed_authority_retirement_consumer() {
    assert_contains(
        AUTHORITY_RETIREMENT_SERVICE,
        "ExecStart=/usr/libexec/dasobjectstore/dasobjectstore-authority-retirement",
    );
    assert_contains(
        AUTHORITY_RETIREMENT_SERVICE,
        "ExecStartPre=/usr/libexec/dasobjectstore/dasobjectstore-authority-retirement-finalize",
    );
    assert_contains(
        AUTHORITY_RETIREMENT_SERVICE,
        "Requires=monas-site-trust-genesis-bootstrap.service",
    );
    assert_contains(
        AUTHORITY_RETIREMENT_SERVICE,
        "After=monas-site-trust-genesis-bootstrap.service",
    );
    assert_not_contains(
        AUTHORITY_RETIREMENT_SERVICE,
        "monas-das-replacement-receipt.service",
    );
    assert_contains(
        AUTHORITY_RETIREMENT_SERVICE,
        "RestrictAddressFamilies=AF_UNIX",
    );
    assert_contains(AUTHORITY_RETIREMENT_SERVICE, "NoNewPrivileges=false");
    assert_not_contains(AUTHORITY_RETIREMENT_SERVICE, "NoNewPrivileges=yes");
    assert_contains(
        AUTHORITY_RETIREMENT_SERVICE,
        "ReadWritePaths=/var/lib/dasobjectstore\n",
    );
    assert_not_contains(
        AUTHORITY_RETIREMENT_SERVICE,
        "ReadWritePaths=/var/lib/dasobjectstore/auth ",
    );
    assert_contains(
        TMPFILES,
        "d /var/lib/dasobjectstore/auth-retired 0700 root root -",
    );
    assert_contains(
        TMPFILES,
        "d /var/lib/dasobjectstore/authority-retirement 0700 root root -",
    );
    for builder in [BUILD_DEB, BUILD_RPM] {
        assert_contains(builder, "dasobjectstore-authority-retirement");
        assert_contains(builder, "dasobjectstore-authority-retirement-finalize");
        assert_contains(builder, "dasobjectstore-authority-retirement.service");
    }
    assert_contains(
        POSTINST,
        "authority_retirement_projection=/etc/dasobjectstore/authority-retirement-projection-finalize-v1.json",
    );
    assert_contains(
        POSTINST,
        "chown root:root \"$authority_retirement_projection\"",
    );
    assert_contains(POSTINST, "chmod 0600 \"$authority_retirement_projection\"");
    assert_contains(
        BUILD_RPM,
        "chown root:root \"\\$authority_retirement_projection\"",
    );
    assert_contains(
        BUILD_RPM,
        "chmod 0600 \"\\$authority_retirement_projection\"",
    );
    for maintainer_script in [POSTINST, BUILD_RPM] {
        assert_contains(
            maintainer_script,
            "protected DAS authority-retirement projection is unsafe",
        );
    }
}

#[test]
fn package_installs_das_owned_report_renderer_wrapper() {
    assert_contains(REPORTING_WRAPPER, "render-report-pdf");
    assert_contains(REPORTING_WRAPPER, "prewarm-report-provider");
    assert_contains(REPORTING_WRAPPER, "verify_container_runtime_access");
    assert_contains(REPORTING_WRAPPER, "grammateus_report_provider install");
    assert_contains(REPORTING_WRAPPER, "sudo usermod -aG docker dasobjectstore");
    assert_contains(REPORTING_WRAPPER, "grammateus_markdown_pdf");
    assert_contains(REPORTING_WRAPPER, "docker_args=(run --rm");
    assert_contains(
        REPORTING_WRAPPER,
        "docker_args+=(\"$container_image\" \"${grammateus_args[@]}\")",
    );
    assert_contains(MAKEFILE, "report-provider");
    assert_contains(MAKEFILE, "grammateus_report_provider");
    assert_contains(
        BUILD_DEB,
        "usr/libexec/dasobjectstore/gnostikon-workflow-control",
    );
    assert_contains(
        BUILD_RPM,
        "/usr/libexec/dasobjectstore/gnostikon-workflow-control",
    );
    assert_contains(BUILD_RPM, "prewarm-report-provider");
    assert_contains(
        BUILD_RPM,
        "grammateus_report_provider install --image grammateus/report:0.8.1",
    );
}

#[test]
fn deb_build_installs_daemon_boundary_assets() {
    assert_contains(
        BUILD_DEB,
        "cargo build --release --locked --no-default-features -p dasobjectstore-daemon",
    );
    assert_contains(
        BUILD_DEB,
        "cargo build --release --locked -p dasobjectstore-remote",
    );
    assert_contains(
        BUILD_DEB,
        "dpkg-deb is required to build the DASObjectStore Debian package.",
    );
    assert_contains(BUILD_DEB, "packaging/cargo-target-dir.sh");
    assert_contains(BUILD_DEB, "das_cargo_target_dir");
    assert_contains(BUILD_DEB, "\"$cargo_target_dir/release/dasobjectstored\"");
    assert_contains(
        BUILD_DEB,
        "\"$cargo_target_dir/release/dasobjectstore-s3-gateway\"",
    );
    assert_contains(
        BUILD_DEB,
        "\"$cargo_target_dir/release/dasobjectstore-remote\"",
    );
    assert_not_contains(BUILD_DEB, "\"$repo_root/target/release/dasobjectstored\"");
    assert_contains(BUILD_DEB, "packaging/web/prepare-web-dist.sh");
    assert_contains(BUILD_DEB, "usr/bin/dasobjectstore-remote");
    assert_contains(BUILD_DEB, "lib/systemd/system/dasobjectstored.service");
    assert_contains(
        BUILD_DEB,
        "lib/systemd/system/dasobjectstore-server.service",
    );
    assert_contains(
        BUILD_DEB,
        "lib/systemd/system/dasobjectstore-s3-gateway.service",
    );
    assert_contains(BUILD_DEB, "etc/dasobjectstore/s3-gateway.json");
    assert_contains(BUILD_DEB, "opt/dasobjectstore/config.json");
    assert_contains(BUILD_DEB, "opt/dasobjectstore/web");
    assert_contains(BUILD_DEB, "usr/lib/sysusers.d/dasobjectstore.conf");
    assert_contains(BUILD_DEB, "usr/lib/tmpfiles.d/dasobjectstore.conf");
    assert_not_contains(BUILD_DEB, "etc/pam.d/dasobjectstore");
    assert_contains(BUILD_DEB, "DEBIAN/postinst");
    assert_contains(BUILD_DEB, DEBIAN_RUNTIME_DEPENDENCIES);
    assert_contains(BUILD_DEB, "X-DASObjectStore-Build-Depends");
}

#[test]
fn remote_deb_validation_tracks_the_declared_linux_target_output() {
    assert_contains(
        BUILD_REMOTE_DEB,
        "cargo build --release --locked -p dasobjectstore-remote --target \"$cargo_target\"",
    );
    assert_contains(
        BUILD_REMOTE_DEB,
        "\"$cargo_target_dir/$cargo_target/release/dasobjectstore-remote\"",
    );
    assert_contains(
        PACKAGE_ASSET_VALIDATOR,
        "\"$cargo_target_dir/$cargo_target/release/dasobjectstore-remote\"",
    );
}

#[test]
fn rpm_build_installs_daemon_boundary_assets() {
    assert_contains(BUILD_RPM, "rpmbuild");
    assert_contains(
        BUILD_RPM,
        "cargo build --release --locked --no-default-features -p dasobjectstore-daemon",
    );
    assert_contains(
        BUILD_RPM,
        "cargo build --release --locked -p dasobjectstore-remote",
    );
    assert_contains(BUILD_RPM, "packaging/cargo-target-dir.sh");
    assert_contains(BUILD_RPM, "das_cargo_target_dir");
    assert_contains(BUILD_RPM, "\"$cargo_target_dir/release/dasobjectstored\"");
    assert_contains(
        BUILD_RPM,
        "\"$cargo_target_dir/release/dasobjectstore-s3-gateway\"",
    );
    assert_contains(
        BUILD_RPM,
        "\"$cargo_target_dir/release/dasobjectstore-remote\"",
    );
    assert_not_contains(BUILD_RPM, "\"$repo_root/target/release/dasobjectstored\"");
    assert_contains(BUILD_RPM, "packaging/web/prepare-web-dist.sh");
    assert_contains(BUILD_RPM, "/usr/bin/dasobjectstore-remote");
    assert_contains(BUILD_RPM, "usr/lib/systemd/system/dasobjectstored.service");
    assert_contains(
        BUILD_RPM,
        "usr/lib/systemd/system/dasobjectstore-server.service",
    );
    assert_contains(
        BUILD_RPM,
        "usr/lib/systemd/system/dasobjectstore-s3-gateway.service",
    );
    assert_contains(BUILD_RPM, "etc/dasobjectstore/s3-gateway.json");
    assert_contains(BUILD_RPM, "opt/dasobjectstore/config.json");
    assert_contains(BUILD_RPM, "opt/dasobjectstore/web");
    assert_contains(BUILD_RPM, "Recommends:      awscli");
    assert_contains(BUILD_RPM, "usr/lib/sysusers.d/dasobjectstore.conf");
    assert_contains(BUILD_RPM, "usr/lib/tmpfiles.d/dasobjectstore.conf");
    assert_not_contains(BUILD_RPM, "etc/pam.d/dasobjectstore");
    assert_contains(
        BUILD_RPM,
        "systemd-sysusers /usr/lib/sysusers.d/dasobjectstore.conf",
    );
    assert_contains(
        BUILD_RPM,
        "systemd-tmpfiles --create /usr/lib/tmpfiles.d/dasobjectstore.conf",
    );
    assert_contains(BUILD_RPM, "Requires:       ca-certificates");
    assert_contains(BUILD_RPM, "Requires:       acl");
    assert_not_contains(BUILD_RPM, "Requires:       pam");
    assert_contains(BUILD_RPM, "usermod -aG docker \"\\$service_user\"");
    assert_contains(
        BUILD_RPM,
        "install -d -o \"\\$service_user\" -g \"\\$service_group\" -m 0750 /var/lib/dasobjectstore/report-rebuild",
    );
    assert_contains(
        BUILD_RPM,
        "install -d -o \"\\$service_user\" -g \"\\$service_group\" -m 0750 /var/lib/dasobjectstore/telemetry",
    );
    assert_contains(BUILD_RPM, "Requires:       /usr/bin/docker");
    assert_contains(BUILD_RPM, "Requires:       docker-buildx-plugin");
    assert_not_contains(BUILD_RPM, "BuildRequires:  pam-devel");
}

#[test]
fn r237_bootstrap_observer_is_packaged_as_a_binary_only() {
    const OBSERVER: &str = "dasobjectstore-r237-bootstrap-observer";
    for builder in [BUILD_DEB, BUILD_RPM] {
        assert_contains(
            builder,
            "\"$cargo_target_dir/release/dasobjectstore-r237-bootstrap-observer\"",
        );
        assert_not_contains(builder, "dasobjectstore-r237-bootstrap-observer.service");
        assert_not_contains(builder, "dasobjectstore-r237-bootstrap-observer.socket");
        assert_not_contains(builder, "dasobjectstore-r237-bootstrap-observer.json");
        assert_not_contains(builder, "dasobjectstore-r237-bootstrap-observer.conf");
        assert_not_contains(builder, "sudo dasobjectstore-r237-bootstrap-observer");
        assert_not_contains(builder, "mnemosyne-r237-custody-marker");
        assert_not_contains(builder, "r237-bootstrap-observer-credential");
        assert_contains(builder, OBSERVER);
    }
}

#[test]
fn web_dist_preparation_requires_real_trunk_assets_for_packages() {
    assert_contains(PREPARE_WEB_DIST, "trunk build --release");
    assert_contains(PREPARE_WEB_DIST, "DASOBJECTSTORE_PREBUILT_WEB_DIST");
    assert_contains(PREPARE_WEB_DIST, "must be an absolute path");
    assert_contains(PREPARE_WEB_DIST, "cargo install trunk");
    assert_contains(PREPARE_WEB_DIST, "rustup target add wasm32-unknown-unknown");
    assert_contains(PREPARE_WEB_DIST, "trunk build --release >&2");
    assert_contains(PREPARE_WEB_DIST, "*.wasm");
    assert_contains(PREPARE_WEB_DIST, "*.js");
    assert_contains(PREPARE_WEB_DIST, "--allow-fallback");
    assert_contains(PREPARE_WEB_DIST, "target/web-fallback/dist");
    assert_contains(PREPARE_WEB_DIST, "index.html");
}

#[test]
fn makefile_exposes_distribution_targets() {
    assert_contains(MAKEFILE, "build:");
    assert_contains(MAKEFILE, "cargo build --release --workspace");
    assert_contains(MAKEFILE, "web:");
    assert_contains(MAKEFILE, "bash packaging/web/prepare-web-dist.sh");
    assert_contains(MAKEFILE, "deb: web");
    assert_contains(MAKEFILE, "bash packaging/debian/build-deb.sh");
    assert_contains(MAKEFILE, "gnostikon");
    assert_contains(MAKEFILE, "rpm: web");
    assert_contains(MAKEFILE, "bash packaging/rpm/build-rpm.sh");
    assert_contains(MAKEFILE, "package: deb rpm");
    assert_contains(MAKEFILE, "distclean: clean");
}

#[test]
fn deb_postinst_rejects_user_owned_managed_root() {
    assert_contains(POSTINST, "service_user=\"dasobjectstore\"");
    assert_contains(POSTINST, "service_group=\"dasobjectstore\"");
    assert_contains(POSTINST, "managed_root=\"/srv/dasobjectstore\"");
    assert_contains(POSTINST, "product_root=\"/opt/dasobjectstore\"");
    assert_contains(
        POSTINST,
        "ensure_owned_dir /var/lib/dasobjectstore/report-rebuild 0750",
    );
    assert_contains(
        POSTINST,
        "ensure_owned_dir /var/lib/dasobjectstore/telemetry 0750",
    );
    assert_contains(POSTINST, "ensure_container_runtime_access");
    assert_contains(POSTINST, "ensure_report_provider");
    assert_contains(POSTINST, "prewarm-report-provider");
    assert_contains(
        POSTINST,
        "grammateus_report_provider install --image grammateus/report:0.8.1",
    );
    assert_contains(POSTINST, "usermod -aG docker \"$service_user\"");
    assert_not_contains(POSTINST, "dasobjectstore-local-auth-helper");
    assert_contains(
        POSTINST,
        "/usr/libexec/dasobjectstore/restart-running-services",
    );
    assert_contains(POSTINST, "reject_user_owned_managed_root \"$managed_root\"");
    assert_contains(
        POSTINST,
        "Managed DAS roots must be owned by $service_user:$service_group",
    );
}

#[test]
fn deb_postinst_repairs_existing_managed_member_roots() {
    assert_contains(POSTINST, "repair_managed_tree()");
    assert_contains(POSTINST, "repair_marked_managed_tree()");
    assert_contains(POSTINST, "profile");
    assert_contains(POSTINST, "namespace marker is missing");
    assert_contains(POSTINST, "ensure_profile_layout()");
    assert_contains(POSTINST, "if [[ ! -e \"$root/ssd\" ]]; then");
    assert_contains(POSTINST, "ensure_owned_dir \"$root/ssd\" 0750");
    assert_contains(POSTINST, "install -d -o root -g root -m 0755 \"$root/hdd\"");
    assert_contains(POSTINST, "chown \"$service_user:$service_group\" \"$root\"");
    assert_contains(POSTINST, "chmod 0750 \"$root\"");
    assert_contains(
        POSTINST,
        "Never recursively traverse a live data plane from a package maintainer",
    );
    assert_contains(
        POSTINST,
        "legacy/adopted trees require the\n  # explicit reconciliation workflow",
    );
    assert!(!POSTINST.contains("-exec chown"));
    assert_contains(POSTINST, "repair_marked_managed_tree \"$managed_root/ssd\"");
    assert_contains(POSTINST, "for root in \"$managed_root\"/hdd/*; do");
    assert_contains(POSTINST, "repair_marked_managed_tree \"$root\"");
    assert_not_contains(POSTINST, "systemctl enable");
    assert_not_contains(POSTINST, "systemctl start");
    assert_contains(
        POSTINST,
        "/usr/libexec/dasobjectstore/restart-running-services",
    );
    assert_not_contains(POSTINST, "systemctl stop");
}

#[test]
fn rpm_post_requires_profile_marker_before_repairing_existing_trees() {
    assert_contains(BUILD_RPM, "repair_marked_managed_tree()");
    assert_contains(BUILD_RPM, "profile");
    assert_contains(BUILD_RPM, "namespace marker is missing");
    assert_contains(BUILD_RPM, "ensure_profile_layout()");
    assert_contains(BUILD_RPM, "if [ ! -e \"\\$root/ssd\" ]; then");
    assert_contains(
        BUILD_RPM,
        "repair_marked_managed_tree \"\\$managed_root/ssd\"",
    );
}

#[test]
fn package_upgrade_restarts_only_running_package_owned_application_services() {
    for script in [POSTINST, BUILD_RPM] {
        assert_no_automatic_unit_activation(script, "dasobjectstore-s3-gateway.service");
        assert_no_automatic_unit_activation(script, "dasobjectstore-server.service");
    }

    assert_contains(
        POSTINST,
        "/usr/libexec/dasobjectstore/restart-running-services",
    );
    assert_contains(
        RESTART_RUNNING_SERVICES,
        "systemctl is-active --quiet \"$unit\"",
    );
    assert_contains(RESTART_RUNNING_SERVICES, "systemctl restart \"$unit\"");
    for unit in [
        "dasobjectstored.service",
        "dasobjectstore-server.service",
        "dasobjectstore-s3-gateway.service",
        "dasobjectstore-workspace-host.service",
    ] {
        assert_contains(RESTART_RUNNING_SERVICES, unit);
    }
    for excluded in [
        "dasobjectstore-garage.service",
        "dasobjectstore-storage-ready.service",
    ] {
        assert_not_contains(RESTART_RUNNING_SERVICES, excluded);
    }
    assert_not_contains(RESTART_RUNNING_SERVICES, "systemctl enable");
    assert_not_contains(RESTART_RUNNING_SERVICES, "systemctl start");

    let accidental = "systemctl enable --now dasobjectstore-s3-gateway.service";
    assert!(unit_activation_is_automatic(
        accidental,
        "dasobjectstore-s3-gateway.service"
    ));
}

fn assert_no_automatic_unit_activation(script: &str, unit: &str) {
    assert!(
        !unit_activation_is_automatic(script, unit),
        "package lifecycle must not automatically activate operator-gated unit `{unit}`"
    );
}

fn unit_activation_is_automatic(script: &str, unit: &str) -> bool {
    let normalized = script.replace("\\\n", " ");
    normalized.lines().any(|line| {
        let line = line.trim();
        line.contains("systemctl")
            && line.contains(unit)
            && ["enable --now", "enable", "start", "restart", "try-restart"]
                .iter()
                .any(|operation| line.contains(operation))
    })
}

fn assert_contains(haystack: &str, needle: &str) {
    assert!(
        haystack.contains(needle),
        "expected package asset to contain `{needle}`"
    );
}

fn assert_not_contains(haystack: &str, needle: &str) {
    assert!(
        !haystack.contains(needle),
        "package asset must not contain `{needle}`"
    );
}
