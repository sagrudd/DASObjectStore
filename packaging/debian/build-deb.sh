#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
source "$repo_root/packaging/clang-development.sh"
if ! LIBCLANG_PATH="$(das_clang_development_library)"; then
  cat >&2 <<ERROR
Native DASObjectStore package builds require clang and libclang.
On Ubuntu/Debian: sudo apt-get install clang libclang-dev
ERROR
  exit 1
fi
export LIBCLANG_PATH
bash "$repo_root/packaging/validate-release-version.sh" "$repo_root"
source "$repo_root/packaging/package-provenance.sh"; das_package_provenance_init "$repo_root"
source "$repo_root/packaging/pinned-mnemosyne-package-sources.sh"; das_package_configure_pinned_mnemosyne_sources "$repo_root"
source "$repo_root/packaging/cargo-target-dir.sh"
source "$repo_root/packaging/custody-review-assets.sh"
package_name="dasobjectstore"
version="$(cargo metadata --no-deps --format-version 1 --manifest-path "$repo_root/Cargo.toml" \
  | sed -n 's/.*"name":"dasobjectstore-cli","version":"\([^"]*\)".*/\1/p')"
version="${version:-0.4.2}"

if ! command -v dpkg-deb >/dev/null 2>&1; then
  cat >&2 <<ERROR
dpkg-deb is required to build the DASObjectStore Debian package.
On Ubuntu/Debian: sudo apt-get install dpkg
ERROR
  exit 1
fi


arch="$(dpkg --print-architecture 2>/dev/null || uname -m)"
cargo_target_dir="$(das_cargo_target_dir "$repo_root")"
build_root="$cargo_target_dir/deb/${package_name}_${version}_${arch}"
package_path="$cargo_target_dir/deb/${package_name}_${version}_${arch}.deb"

packaging_debian="$repo_root/packaging/debian"
packaging_linux="$repo_root/packaging/linux"
packaging_product="$packaging_linux/opt/dasobjectstore"
packaging_reporting="$repo_root/packaging/reporting"
packaging_expedition="$repo_root/packaging/expedition"
web_dist="$(bash "$repo_root/packaging/web/prepare-web-dist.sh")"
bash "$packaging_debian/validate-package-assets.sh"

cargo build --release --locked -p dasobjectstore-cli --manifest-path "$repo_root/Cargo.toml"
# Package builds are deliberately feature-minimal: development self-signing
# is a workspace-only test aid and must never enter a DEB payload.
cargo build --release --locked --no-default-features -p dasobjectstore-daemon --manifest-path "$repo_root/Cargo.toml"
cargo build --release --locked -p dasobjectstore-remote --manifest-path "$repo_root/Cargo.toml"
cargo build --release --locked -p dasobjectstore-workspace-host --manifest-path "$repo_root/Cargo.toml"
cargo build --release --locked -p dasobjectstore-mnemosyne --bin dasobjectstore-authority-retirement --manifest-path "$repo_root/Cargo.toml"
cargo build --release --locked -p dasobjectstore-mnemosyne --bin dasobjectstore-authority-retirement-finalize --manifest-path "$repo_root/Cargo.toml"

rm -rf "$build_root"
install -d \
  "$build_root/DEBIAN" \
  "$build_root/etc/dasobjectstore" \
  "$build_root/etc/dasobjectstore-remote/site-trust.d" \
  "$build_root/etc/dasobjectstore-remote/site-trust-sources.d" \
  "$build_root/lib/systemd/system" \
  "$build_root/opt/dasobjectstore" \
  "$build_root/opt/dasobjectstore/web" \
  "$build_root/usr/bin" \
  "$build_root/usr/libexec/dasobjectstore" \
  "$build_root/usr/lib/sysusers.d" \
  "$build_root/usr/lib/tmpfiles.d" \
  "$build_root/usr/share/doc/$package_name" \
  "$build_root/usr/share/doc/$package_name/contracts/synoptikon-projection"
install -m 0755 "$cargo_target_dir/release/dasobjectstore" "$build_root/usr/bin/dasobjectstore"
install -m 0755 "$cargo_target_dir/release/dasobjectstore-server" \
  "$build_root/usr/bin/dasobjectstore-server"
install -m 0755 "$cargo_target_dir/release/dasobjectstore-s3-gateway" \
  "$build_root/usr/bin/dasobjectstore-s3-gateway"
install -m 0755 "$cargo_target_dir/release/dasobjectstore-r237-bootstrap-observer" \
  "$build_root/usr/bin/dasobjectstore-r237-bootstrap-observer"
install -m 0755 "$cargo_target_dir/release/dasobjectstored" \
  "$build_root/usr/bin/dasobjectstored"
install -m 0755 "$cargo_target_dir/release/dasobjectstore-remote" \
  "$build_root/usr/bin/dasobjectstore-remote"
install -m 0755 "$cargo_target_dir/release/dasobjectstore-workspace-host" \
  "$build_root/usr/libexec/dasobjectstore/dasobjectstore-workspace-host"
install -m 0755 "$cargo_target_dir/release/dasobjectstore-authority-retirement" \
  "$build_root/usr/libexec/dasobjectstore/dasobjectstore-authority-retirement"
install -m 0755 "$cargo_target_dir/release/dasobjectstore-authority-retirement-finalize" \
  "$build_root/usr/libexec/dasobjectstore/dasobjectstore-authority-retirement-finalize"
install -m 0755 "$packaging_reporting/gnostikon-workflow-control" \
  "$build_root/usr/libexec/dasobjectstore/gnostikon-workflow-control"
install -m 0755 "$packaging_linux/usr/libexec/dasobjectstore/prepare-external-mount-traversal" \
  "$build_root/usr/libexec/dasobjectstore/prepare-external-mount-traversal"
install -m 0755 "$packaging_linux/usr/libexec/dasobjectstore/prepare-monas-managed-root-traversal" \
  "$build_root/usr/libexec/dasobjectstore/prepare-monas-managed-root-traversal"
install -m 0755 "$packaging_linux/usr/libexec/dasobjectstore/configure-external-mount-policy" \
  "$build_root/usr/libexec/dasobjectstore/configure-external-mount-policy"
install -m 0755 "$packaging_linux/usr/libexec/dasobjectstore/verify-managed-storage-mounts" \
  "$build_root/usr/libexec/dasobjectstore/verify-managed-storage-mounts"
install -m 0755 "$packaging_linux/usr/libexec/dasobjectstore/migrate-monas-integrated-config" \
  "$build_root/usr/libexec/dasobjectstore/migrate-monas-integrated-config"
install -m 0755 "$packaging_linux/usr/libexec/dasobjectstore/manage-monas-access-boundary" \
  "$build_root/usr/libexec/dasobjectstore/manage-monas-access-boundary"
install -m 0755 "$packaging_linux/usr/libexec/dasobjectstore/restart-running-services" \
  "$build_root/usr/libexec/dasobjectstore/restart-running-services"
install -m 0644 "$repo_root/README.md" "$build_root/usr/share/doc/$package_name/README.md"
install -m 0644 "$repo_root/docs/contracts/remote-site-trust-provisioning-v1.md" \
  "$build_root/usr/share/doc/$package_name/remote-site-trust-provisioning-v1.md"
install -m 0644 "$repo_root/docs/schemas/dasobjectstore.remote-site-trust-source.v1.schema.json" \
  "$build_root/usr/share/doc/$package_name/remote-site-trust-source-v1.schema.json"
install -m 0644 "$repo_root/docs/schemas/dasobjectstore.synoptikon-projection.v1.schema.json" \
  "$build_root/usr/share/doc/$package_name/contracts/synoptikon-projection/schema-v1.json"
install -m 0644 "$repo_root/crates/dasobjectstore-core/fixtures/synoptikon-projection/request-v1.json" \
  "$build_root/usr/share/doc/$package_name/contracts/synoptikon-projection/request-v1.json"
install -m 0644 "$repo_root/crates/dasobjectstore-core/fixtures/synoptikon-projection/readiness-v1.json" \
  "$build_root/usr/share/doc/$package_name/contracts/synoptikon-projection/readiness-v1.json"
install -m 0644 "$packaging_linux/etc/dasobjectstore/daemon.json" \
  "$build_root/etc/dasobjectstore/daemon.json"
install -m 0640 "$packaging_linux/etc/dasobjectstore/managed-storage.v1.json" \
  "$build_root/etc/dasobjectstore/managed-storage.v1.json"
install -m 0640 "$packaging_linux/etc/dasobjectstore/s3-gateway.json" \
  "$build_root/etc/dasobjectstore/s3-gateway.json"
install -m 0640 "$packaging_linux/etc/dasobjectstore/workspace-host.json" \
  "$build_root/etc/dasobjectstore/workspace-host.json"
install -m 0644 "$packaging_product/config.json" \
  "$build_root/opt/dasobjectstore/config.json"
install -m 0644 "$packaging_product/plugin-process-descriptor.json" \
  "$build_root/opt/dasobjectstore/plugin-process-descriptor.json"
install -m 0644 "$packaging_linux/systemd/dasobjectstored.service" \
  "$build_root/lib/systemd/system/dasobjectstored.service"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-storage-ready.service" \
  "$build_root/lib/systemd/system/dasobjectstore-storage-ready.service"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-garage.service" \
  "$build_root/lib/systemd/system/dasobjectstore-garage.service"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-server.service" \
  "$build_root/lib/systemd/system/dasobjectstore-server.service"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-s3-gateway.service" \
  "$build_root/lib/systemd/system/dasobjectstore-s3-gateway.service"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-source-access.service" \
  "$build_root/lib/systemd/system/dasobjectstore-source-access.service"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-source-access.path" \
  "$build_root/lib/systemd/system/dasobjectstore-source-access.path"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-control.slice" \
  "$build_root/lib/systemd/system/dasobjectstore-control.slice"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-storage.slice" \
  "$build_root/lib/systemd/system/dasobjectstore-storage.slice"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-workspace-host.service" \
  "$build_root/lib/systemd/system/dasobjectstore-workspace-host.service"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-workspace-host.socket" \
  "$build_root/lib/systemd/system/dasobjectstore-workspace-host.socket"
install -m 0644 "$packaging_linux/systemd/dasobjectstore-authority-retirement.service" \
  "$build_root/lib/systemd/system/dasobjectstore-authority-retirement.service"
install -m 0644 "$packaging_linux/sysusers.d/dasobjectstore.conf" \
  "$build_root/usr/lib/sysusers.d/dasobjectstore.conf"
install -m 0644 "$packaging_linux/tmpfiles.d/dasobjectstore.conf" \
  "$build_root/usr/lib/tmpfiles.d/dasobjectstore.conf"
das_stage_custody_review_assets "$build_root"
"$packaging_expedition/stage-development-validation-cohort.sh" "$build_root"
cp -a "$web_dist/." "$build_root/opt/dasobjectstore/web/"
install -m 0755 "$packaging_debian/postinst" "$build_root/DEBIAN/postinst"
install -m 0755 "$packaging_debian/prerm" "$build_root/DEBIAN/prerm"
install -m 0755 "$packaging_debian/postrm" "$build_root/DEBIAN/postrm"
printf '%s\n' '/opt/dasobjectstore/config.json' >"$build_root/DEBIAN/conffiles"
printf '%s\n' '/etc/dasobjectstore/workspace-host.json' >>"$build_root/DEBIAN/conffiles"
printf '%s\n' '/etc/dasobjectstore/managed-storage.v1.json' >>"$build_root/DEBIAN/conffiles"
printf '%s\n' '/etc/dasobjectstore/s3-gateway.json' >>"$build_root/DEBIAN/conffiles"

bash "$repo_root/packaging/validate-package-auth-content.sh" "$build_root"
das_package_normalize_tree "$build_root"

cat >"$build_root/DEBIAN/control" <<CONTROL
Package: $package_name
Version: $version
Section: utils
Priority: optional
Architecture: $arch
Maintainer: DASObjectStore contributors
Depends: ca-certificates, openssh-client, acl, mergerfs, nfs-kernel-server, python3, quota, smartmontools, udisks2, docker.io | docker-ce, docker-buildx | docker-buildx-plugin
Provides: dasobjectstore-remote
Conflicts: dasobjectstore-remote
Replaces: dasobjectstore-remote
Recommends: awscli
X-DASObjectStore-Build-Depends: rustc, cargo, trunk, wasm32-unknown-unknown, clang, libclang-dev, dpkg, docker-buildx
Homepage: https://github.com/sagrudd/DASObjectStore
Description: SSD-first DAS-backed object store for bioinformatics
 DASObjectStore provides CLI and service binaries for staging objects on SSD
 and settling verified copies onto DAS or NAS storage endpoints. Long-running
 CLI operations may expose embedded terminal views through command flags.
CONTROL

SOURCE_DATE_EPOCH="$DAS_PACKAGE_SOURCE_EPOCH" dpkg-deb --build --root-owner-group "$build_root" "$package_path"
das_package_write_provenance "$package_path" appliance "$arch"
das_package_write_pinned_dependency_provenance "$package_path"
printf '%s\n' "$package_path"
