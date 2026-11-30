#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
service="$repo_root/packaging/linux/systemd/dasobjectstored.service"
storage_ready_service="$repo_root/packaging/linux/systemd/dasobjectstore-storage-ready.service"
garage_service="$repo_root/packaging/linux/systemd/dasobjectstore-garage.service"
web_service="$repo_root/packaging/linux/systemd/dasobjectstore-server.service"
s3_gateway_service="$repo_root/packaging/linux/systemd/dasobjectstore-s3-gateway.service"
source_access_service="$repo_root/packaging/linux/systemd/dasobjectstore-source-access.service"
source_access_path="$repo_root/packaging/linux/systemd/dasobjectstore-source-access.path"
control_slice="$repo_root/packaging/linux/systemd/dasobjectstore-control.slice"
storage_slice="$repo_root/packaging/linux/systemd/dasobjectstore-storage.slice"
workspace_host_service="$repo_root/packaging/linux/systemd/dasobjectstore-workspace-host.service"
workspace_host_socket="$repo_root/packaging/linux/systemd/dasobjectstore-workspace-host.socket"
authority_retirement_service="$repo_root/packaging/linux/systemd/dasobjectstore-authority-retirement.service"
source_access_helper="$repo_root/packaging/linux/usr/libexec/dasobjectstore/prepare-external-mount-traversal"
monas_root_traversal_helper="$repo_root/packaging/linux/usr/libexec/dasobjectstore/prepare-monas-managed-root-traversal"
monas_access_helper="$repo_root/packaging/linux/usr/libexec/dasobjectstore/manage-monas-access-boundary"
mount_policy_helper="$repo_root/packaging/linux/usr/libexec/dasobjectstore/configure-external-mount-policy"
storage_mount_helper="$repo_root/packaging/linux/usr/libexec/dasobjectstore/verify-managed-storage-mounts"
restart_running_services_helper="$repo_root/packaging/linux/usr/libexec/dasobjectstore/restart-running-services"
sysusers="$repo_root/packaging/linux/sysusers.d/dasobjectstore.conf"
tmpfiles="$repo_root/packaging/linux/tmpfiles.d/dasobjectstore.conf"
daemon_config="$repo_root/packaging/linux/etc/dasobjectstore/daemon.json"
managed_storage_manifest="$repo_root/packaging/linux/etc/dasobjectstore/managed-storage.v1.json"
s3_gateway_config="$repo_root/packaging/linux/etc/dasobjectstore/s3-gateway.json"
workspace_host_config="$repo_root/packaging/linux/etc/dasobjectstore/workspace-host.json"
web_config="$repo_root/packaging/linux/opt/dasobjectstore/config.json"
plugin_process_descriptor="$repo_root/packaging/linux/opt/dasobjectstore/plugin-process-descriptor.json"
reporting_wrapper="$repo_root/packaging/reporting/gnostikon-workflow-control"
postinst="$repo_root/packaging/debian/postinst"
prerm="$repo_root/packaging/debian/prerm"
postrm="$repo_root/packaging/debian/postrm"
build_deb="$repo_root/packaging/debian/build-deb.sh"
build_rpm="$repo_root/packaging/rpm/build-rpm.sh"
build_remote_deb="$repo_root/packaging/debian/build-remote-deb.sh"
build_remote_rpm="$repo_root/packaging/rpm/build-remote-rpm.sh"
cargo_target_dir_helper="$repo_root/packaging/cargo-target-dir.sh"
prepare_web_dist="$repo_root/packaging/web/prepare-web-dist.sh"
package_auth_guard="$repo_root/packaging/validate-package-auth-content.sh"
pinned_sources="$repo_root/packaging/pinned-mnemosyne-package-sources.sh"
pinned_sources_test="$repo_root/packaging/tests/pinned-mnemosyne-package-sources.sh"
monas_access_test="$repo_root/packaging/tests/monas-access-boundary.sh"
storage_startup_test="$repo_root/packaging/tests/resource-bound-storage-startup.sh"
garage_renderer="$repo_root/crates/dasobjectstore-object-service/src/garage.rs"
custody_review_asset_stager="$repo_root/packaging/custody-review-assets.sh"
custody_service_template="$repo_root/packaging/linux/systemd/dasobjectstore-custody-garage.service.template"
custody_compose_template="$repo_root/packaging/linux/templates/custody-garage.compose.yml.template"
custody_credential_template="$repo_root/packaging/linux/systemd/dasobjectstored-custody-credentials.conf.template"
custody_review_readme="$repo_root/docs/user/local-custody-review-assets.rst"
development_validation_stager="$repo_root/packaging/expedition/stage-development-validation-cohort.sh"
development_validation_test="$repo_root/packaging/tests/dasobjectstore-development-validation-cohort.sh"

require_file() {
  local path="$1"
  if [[ ! -f "$path" ]]; then
    printf 'missing package asset: %s\n' "$path" >&2
    exit 1
  fi
}

require_executable() {
  local path="$1"
  if [[ ! -x "$path" ]]; then
    printf 'package asset must be executable: %s\n' "$path" >&2
    exit 1
  fi
}

require_text() {
  local path="$1"
  local expected="$2"
  if ! grep -Fq -- "$expected" "$path"; then
    printf 'package asset %s must contain: %s\n' "$path" "$expected" >&2
    exit 1
  fi
}

require_pattern() {
  local path="$1"
  local expected="$2"
  if ! grep -Eq -- "$expected" "$path"; then
    printf 'package asset %s must match: %s\n' "$path" "$expected" >&2
    exit 1
  fi
}

require_absent() {
  local path="$1"
  local forbidden="$2"
  if grep -Fq -- "$forbidden" "$path"; then
    printf 'package build asset %s must not contain: %s\n' "$path" "$forbidden" >&2
    exit 1
  fi
}

require_file "$service"
require_file "$storage_ready_service"
require_file "$garage_service"
require_file "$web_service"
require_file "$s3_gateway_service"
require_file "$source_access_service"
require_file "$source_access_path"
require_file "$control_slice"
require_file "$storage_slice"
require_file "$workspace_host_service"
require_file "$workspace_host_socket"
require_file "$authority_retirement_service"
require_file "$source_access_helper"
require_file "$monas_root_traversal_helper"
require_file "$monas_access_helper"
require_file "$mount_policy_helper"
require_file "$storage_mount_helper"
require_file "$restart_running_services_helper"
require_executable "$storage_mount_helper"
require_executable "$restart_running_services_helper"
require_file "$sysusers"
require_file "$tmpfiles"
require_file "$daemon_config"
require_file "$managed_storage_manifest"
require_file "$s3_gateway_config"
require_file "$workspace_host_config"
require_file "$web_config"
require_file "$plugin_process_descriptor"
require_file "$reporting_wrapper"
require_file "$postinst"
require_file "$prerm"
require_file "$postrm"
require_file "$build_deb"
require_file "$build_rpm"
require_file "$build_remote_deb"
require_file "$build_remote_rpm"
require_file "$prepare_web_dist"
require_file "$package_auth_guard"
require_file "$pinned_sources"
require_file "$pinned_sources_test"
require_executable "$pinned_sources_test"
require_file "$monas_access_test"
require_file "$storage_startup_test"
require_file "$garage_renderer"
require_file "$custody_review_asset_stager"
require_file "$custody_service_template"
require_file "$custody_compose_template"
require_file "$custody_credential_template"
require_file "$custody_review_readme"
require_file "$development_validation_stager"
require_executable "$development_validation_stager"
require_file "$development_validation_test"
require_executable "$development_validation_test"

require_text "$service" "User=dasobjectstore"
require_text "$service" "Group=dasobjectstore"
require_absent "$service" "RuntimeDirectory=dasobjectstore"
require_absent "$service" "StateDirectory=dasobjectstore"
require_text "$service" "manage-monas-access-boundary pre-start"
require_text "$service" "manage-monas-access-boundary publish-socket"
require_text "$service" "manage-monas-access-boundary retire-socket"
require_text "$service" "Environment=DASOBJECTSTORE_STORE_REGISTRY_PATH=/var/lib/dasobjectstore/stores.json"
require_text "$service" "BindsTo=dasobjectstore-storage-ready.service"
require_pattern "$service" '^After=.*dasobjectstore-storage-ready\.service'
require_text "$service" "Slice=dasobjectstore-storage.slice"
require_absent "$service" "CPUAccounting="
require_absent "$web_service" "CPUAccounting="
require_absent "$web_service" "RuntimeDirectory=dasobjectstore"
require_absent "$web_service" "StateDirectory=dasobjectstore"
require_absent "$s3_gateway_service" "RuntimeDirectory=dasobjectstore"
require_absent "$s3_gateway_service" "StateDirectory=dasobjectstore"
require_text "$service" "MemoryAccounting=true"
require_text "$service" "IOAccounting=true"
require_text "$service" "ProtectHome=read-only"
require_text "$service" "ReadWritePaths=/run/dasobjectstore /var/lib/dasobjectstore /var/log/dasobjectstore /srv/dasobjectstore"

require_text "$storage_ready_service" "Type=simple"
require_text "$storage_ready_service" "ExecStartPre=/usr/libexec/dasobjectstore/verify-managed-storage-mounts --manifest /etc/dasobjectstore/managed-storage.v1.json"
require_text "$storage_ready_service" "ExecStart=/usr/libexec/dasobjectstore/verify-managed-storage-mounts --manifest /etc/dasobjectstore/managed-storage.v1.json --watch --interval-seconds 2"
require_text "$storage_ready_service" "Before=dasobjectstored.service dasobjectstore-garage.service"
require_text "$garage_service" "BindsTo=dasobjectstore-storage-ready.service"
require_pattern "$garage_service" '^After=.*dasobjectstore-storage-ready\.service'
require_text "$managed_storage_manifest" '"schema_version": 1'
require_text "$managed_storage_manifest" '"ssd"'
require_text "$managed_storage_manifest" '"hdds"'
require_text "$storage_mount_helper" "findmnt"
require_text "$storage_mount_helper" "mount"
require_text "$restart_running_services_helper" 'systemctl is-active --quiet "$unit"'
require_text "$restart_running_services_helper" 'systemctl restart "$unit"'
require_absent "$restart_running_services_helper" 'systemctl enable'
require_absent "$restart_running_services_helper" 'systemctl start'
require_absent "$restart_running_services_helper" 'dasobjectstore-garage.service'
require_absent "$restart_running_services_helper" 'dasobjectstore-storage-ready.service'
require_text "$garage_renderer" 'restart: \"no\"'
require_absent "$garage_renderer" 'push_str("    restart: unless-stopped'

require_text "$custody_review_asset_stager" 'CUSTODY_REVIEW_DOC_RELATIVE_DIR="usr/share/doc/dasobjectstore/custody-review"'
require_text "$custody_service_template" 'REVIEWED INERT PACKAGE ASSET'
require_absent "$custody_service_template" '[Install]'
require_text "$custody_compose_template" 'REVIEWED INERT PACKAGE ASSET'
require_text "$custody_credential_template" 'REVIEWED INERT PACKAGE ASSET'
if grep -Eq '^[[:space:]]*(Environment|EnvironmentFile|LoadCredentialEncrypted)=' "$custody_credential_template"; then
  printf 'custody credential template must not contain an active environment or credential directive\n' >&2
  exit 1
fi
if awk '/^[[:space:]]*($|#|\[Service\])/{next} {exit 1}' "$custody_credential_template"; then
  :
else
  printf 'custody credential template must contain comments and [Service] only\n' >&2
  exit 1
fi

custody_payload_root="$(mktemp -d)"
custody_symlink_fixture_root="$(mktemp -d)"
trap 'rm -rf "$custody_payload_root" "$custody_symlink_fixture_root"' EXIT
"$custody_review_asset_stager" "$custody_payload_root"
custody_review_dir="$custody_payload_root/usr/share/doc/dasobjectstore/custody-review"
for asset in \
  README.rst \
  custody-garage.compose.yml.template \
  dasobjectstore-custody-garage.service.template \
  dasobjectstored-custody-credentials.conf.template; do
  require_file "$custody_review_dir/$asset"
  if [[ "$(uname -s)" == "Darwin" ]]; then
    custody_asset_mode="$(stat -f '%Lp' "$custody_review_dir/$asset")"
  else
    custody_asset_mode="$(stat -c '%a' "$custody_review_dir/$asset")"
  fi
  if [[ "$custody_asset_mode" != "644" ]]; then
    printf 'custody review asset must be mode 0644: %s\n' "$asset" >&2
    exit 1
  fi
done
expected_custody_payload_files=$'./usr/share/doc/dasobjectstore/custody-review/README.rst\n./usr/share/doc/dasobjectstore/custody-review/custody-garage.compose.yml.template\n./usr/share/doc/dasobjectstore/custody-review/dasobjectstore-custody-garage.service.template\n./usr/share/doc/dasobjectstore/custody-review/dasobjectstored-custody-credentials.conf.template'
actual_custody_payload_files="$(cd "$custody_payload_root" && find . -type f -print | LC_ALL=C sort)"
if [[ "$actual_custody_payload_files" != "$expected_custody_payload_files" ]]; then
  printf 'custody review staging produced an unexpected payload:\n%s\n' "$actual_custody_payload_files" >&2
  exit 1
fi
for forbidden in \
  etc/dasobjectstore/custody-garage.compose.yml \
  etc/dasobjectstore/custody-garage.toml \
  etc/systemd/system/dasobjectstored.service.d \
  lib/systemd/system/dasobjectstore-custody-garage.service \
  usr/lib/systemd/system/dasobjectstore-custody-garage.service \
  var/lib/dasobjectstore/custody-activation.json \
  var/lib/dasobjectstore/custody-garage \
  srv/dasobjectstore/custody; do
  if [[ -e "$custody_payload_root/$forbidden" ]]; then
    printf 'custody review staging must not create: %s\n' "$forbidden" >&2
    exit 1
  fi
done
if "$custody_review_asset_stager" / >/dev/null 2>&1; then
  printf 'custody review stager must refuse the live root filesystem\n' >&2
  exit 1
fi
"$development_validation_test"
custody_payload_link="$custody_payload_root-link"
ln -s "$custody_payload_root" "$custody_payload_link"
if "$custody_review_asset_stager" "$custody_payload_link" >/dev/null 2>&1; then
  printf 'custody review stager must refuse a symlinked payload root\n' >&2
  exit 1
fi
rm -f "$custody_payload_link"

assert_custody_review_symlink_refusal() {
  local label="$1"
  local relative_path="$2"
  local destination_kind="$3"
  local fixture="$custody_symlink_fixture_root/$label-payload"
  local escape="$custody_symlink_fixture_root/$label-escape"
  local sentinel="$escape/sentinel"
  local destination
  local escaped_entries

  install -d "$fixture" "$escape"
  printf 'must-remain-unmodified\n' >"$sentinel"
  destination="$fixture/$relative_path"
  install -d "$(dirname "$destination")"
  if [[ "$destination_kind" == "file" ]]; then
    ln -s "$sentinel" "$destination"
  else
    ln -s "$escape" "$destination"
  fi
  if "$custody_review_asset_stager" "$fixture" >/dev/null 2>&1; then
    printf 'custody review stager must refuse symlinked destination: %s\n' "$relative_path" >&2
    exit 1
  fi
  if [[ "$(cat "$sentinel")" != "must-remain-unmodified" ]]; then
    printf 'custody review stager wrote through symlinked destination: %s\n' "$relative_path" >&2
    exit 1
  fi
  escaped_entries="$(find "$escape" -mindepth 1 -maxdepth 1 -print | LC_ALL=C sort)"
  if [[ "$escaped_entries" != "$sentinel" ]]; then
    printf 'custody review stager affected symlink escape path: %s\n' "$relative_path" >&2
    exit 1
  fi
}

for custody_component in \
  usr \
  usr/share \
  usr/share/doc \
  usr/share/doc/dasobjectstore \
  usr/share/doc/dasobjectstore/custody-review; do
  assert_custody_review_symlink_refusal \
    "component-${custody_component//\//-}" \
    "$custody_component" \
    directory
done
for custody_asset in \
  README.rst \
  custody-garage.compose.yml.template \
  dasobjectstore-custody-garage.service.template \
  dasobjectstored-custody-credentials.conf.template; do
  assert_custody_review_symlink_refusal \
    "asset-${custody_asset}" \
    "usr/share/doc/dasobjectstore/custody-review/$custody_asset" \
    file
done

require_text "$web_service" "User=dasobjectstore"
require_text "$web_service" "Group=dasobjectstore"
require_text "$web_service" "NoNewPrivileges=false"
require_text "$web_service" "Slice=dasobjectstore-control.slice"
require_text "$web_service" "OOMScoreAdjust=-250"
require_text "$web_service" "ExecStart=/usr/bin/dasobjectstore-server --config /opt/dasobjectstore/config.json --generate-missing-tls"
require_text "$web_service" "SupplementaryGroups=mnemosyne-pistis-das"
require_text "$web_service" "ExecStartPost=/usr/libexec/dasobjectstore/manage-monas-access-boundary publish-plugin-socket"
require_text "$web_service" "ReadWritePaths=/run/dasobjectstore /var/lib/dasobjectstore /var/log/dasobjectstore /opt/dasobjectstore"
require_text "$authority_retirement_service" "NoNewPrivileges=false"
require_absent "$authority_retirement_service" "NoNewPrivileges=yes"
require_text "$s3_gateway_service" "Requires=dasobjectstored.service"
require_text "$s3_gateway_service" "NoNewPrivileges=true"
require_text "$s3_gateway_service" "ExecStart=/usr/bin/dasobjectstore-s3-gateway --config /etc/dasobjectstore/s3-gateway.json"
require_absent "$s3_gateway_service" "[Install]"
require_text "$source_access_service" "ExecStart=/usr/libexec/dasobjectstore/prepare-external-mount-traversal"
require_text "$source_access_path" "PathChanged=/run/media"
require_text "$source_access_path" "PathChanged=/media"
require_text "$source_access_helper" 'setfacl -m "u:${service_user}:--x" "$path"'
require_text "$monas_root_traversal_helper" 'shared_group="mnemosyne-pistis-das"'
require_text "$monas_root_traversal_helper" 'setfacl -m "g:${shared_group}:${permissions},m::rwx"'
require_text "$monas_root_traversal_helper" 'grep -q '\''^role=hdd:'\'' "$marker"'
require_text "$storage_ready_service" 'ExecStartPre=/usr/libexec/dasobjectstore/prepare-monas-managed-root-traversal'
require_text "$control_slice" "CPUWeight=200"
require_text "$control_slice" "IOWeight=200"
require_text "$control_slice" "MemoryLow=256M"
require_text "$storage_slice" "CPUWeight=80"
require_text "$storage_slice" "IOWeight=80"
require_text "$storage_slice" "MemoryHigh=75%"
require_text "$workspace_host_service" "User=root"
require_text "$workspace_host_service" "ProtectSystem=strict"
require_text "$workspace_host_service" "ReadWritePaths=/srv/dasobjectstore /etc/exports.d"
require_text "$workspace_host_service" "CapabilityBoundingSet=CAP_DAC_OVERRIDE CAP_FOWNER CAP_SYS_ADMIN"
require_text "$workspace_host_socket" "SocketGroup=dasobjectstore"
require_text "$workspace_host_socket" "SocketMode=0660"
require_text "$workspace_host_config" '"schema_version": 1'
require_text "$mount_policy_helper" 'UDISKS_MOUNT_OPTIONS_EXFAT_DEFAULTS'
require_text "$mount_policy_helper" 'UDISKS_MOUNT_OPTIONS_NTFS_DEFAULTS'
require_text "$mount_policy_helper" 'uid=\$\$UID,gid='
require_absent "$mount_policy_helper" 'uid=\$UID,gid='

require_text "$sysusers" "u dasobjectstore"
require_text "$sysusers" "g dasobjectstore"
require_text "$sysusers" "g dasobjectstore-admin"
require_text "$sysusers" "g mnemosyne-pistis-das"

require_text "$tmpfiles" "z /srv/dasobjectstore 0750 dasobjectstore dasobjectstore -"
require_text "$tmpfiles" "d /run/dasobjectstore 0750 dasobjectstore mnemosyne-pistis-das -"
require_text "$tmpfiles" "d /var/lib/dasobjectstore 0750 dasobjectstore mnemosyne-pistis-das -"
require_text "$tmpfiles" "d /opt/dasobjectstore 0750 root dasobjectstore -"
require_text "$tmpfiles" "d /var/lib/dasobjectstore/object-service 0700 dasobjectstore dasobjectstore -"
require_text "$tmpfiles" "d /var/lib/dasobjectstore/report-rebuild 0750 dasobjectstore dasobjectstore -"
require_text "$tmpfiles" "d /var/lib/dasobjectstore/telemetry 0750 dasobjectstore dasobjectstore -"
require_text "$web_config" "\"bind_address\": \"0.0.0.0\""
require_text "$web_config" "\"https_port\": 8448"
require_text "$plugin_process_descriptor" '"schema": "mnemosyne.plugin-process-descriptor/v1"'
require_text "$plugin_process_descriptor" '"productId": "dasobjectstore"'
require_text "$plugin_process_descriptor" '"upstreamUnixSocket": "/run/dasobjectstore/plugin-process.sock"'
require_text "$plugin_process_descriptor" '"healthPath": "/health"'
require_text "$plugin_process_descriptor" '"uiMount": "/products/dasobjectstore/"'
require_text "$plugin_process_descriptor" '"apiMount": "/products/dasobjectstore/api/"'
require_text "$plugin_process_descriptor" '"audience": "monas:dasobjectstore"'
require_text "$daemon_config" "\"socket_path\": \"/run/dasobjectstore/dasobjectstored.sock\""
require_text "$daemon_config" "\"telemetry\": {"
require_text "$daemon_config" "\"cadence_seconds\": 30"
require_text "$s3_gateway_config" "\"port\": 3900"

require_text "$postinst" "service_user=\"dasobjectstore\""
require_text "$postinst" "managed_root=\"/srv/dasobjectstore\""
require_text "$postinst" "product_root=\"/opt/dasobjectstore\""
require_text "$postinst" 'ensure_owned_dir /var/lib/dasobjectstore/report-rebuild 0750'
require_text "$postinst" 'ensure_owned_dir /var/lib/dasobjectstore/object-service 0700'
require_text "$postinst" 'ensure_owned_dir /var/lib/dasobjectstore/telemetry 0750'
require_text "$postinst" 'ensure_container_runtime_access'
require_text "$postinst" 'admin_group="dasobjectstore-admin"'
require_text "$postinst" 'shared_monas_group="mnemosyne-pistis-das"'
require_text "$postinst" 'ensure_web_admin_peer_membership'
require_text "$postinst" 'configure-external-mount-policy'
require_text "$postinst" 'usermod -aG "$admin_group" "$service_user"'
require_text "$postinst" 'usermod -aG docker "$service_user"'
require_text "$postinst" "find /etc/dasobjectstore -maxdepth 1 -type f -name '*.json'"
require_text "$postinst" "-exec chgrp \"\$service_group\" {} +"
require_text "$postinst" "-exec chmod 0640 {} +"
require_text "$postinst" 'authority_retirement_projection=/etc/dasobjectstore/authority-retirement-projection-finalize-v1.json'
require_text "$postinst" 'chown root:root "$authority_retirement_projection"'
require_text "$postinst" 'chmod 0600 "$authority_retirement_projection"'
require_text "$postinst" 'protected DAS authority-retirement projection is unsafe'
require_text "$postinst" 'reject_user_owned_managed_root "$managed_root"'
require_text "$postinst" 'repair_marked_managed_tree()'
require_text "$postinst" 'profile'
require_text "$postinst" 'namespace marker is missing'
require_text "$postinst" 'ensure_profile_layout()'
require_text "$postinst" 'if [[ ! -e "$root/ssd" ]]; then'
require_text "$postinst" 'ensure_owned_dir "$root/ssd" 0750'
require_text "$postinst" 'install -d -o root -g root -m 0755 "$root/hdd"'
require_text "$postinst" 'repair_marked_managed_tree "$managed_root/ssd"'
require_text "$postinst" 'repair_marked_managed_tree "$root"'
require_text "$postinst" 'store_registry_state=/var/lib/dasobjectstore/stores.json'
require_text "$postinst" 'manage-monas-access-boundary publish-identity'
require_text "$postinst" 'store_registry_config=/etc/dasobjectstore/stores.json'
require_text "$postinst" 'Package installation must not alter a live storage data plane'
require_text "$postinst" '/usr/libexec/dasobjectstore/restart-running-services'
require_absent "$postinst" 'systemctl enable'
require_absent "$postinst" 'systemctl start'
require_absent "$postinst" 'systemctl restart'
require_absent "$postinst" 'systemctl stop'
require_absent "$prerm" 'systemctl stop'
require_text "$postinst" 'Managed DAS roots must be owned by $service_user:$service_group'
require_text "$prerm" 'remove|deconfigure'
require_text "$prerm" 'upgrade|failed-upgrade'
require_text "$prerm" 'systemctl disable --now'
require_text "$postrm" 'systemctl daemon-reload'
require_text "$postrm" 'package removal is never that'

require_text "$build_deb" "cargo build --release --locked --no-default-features -p dasobjectstore-daemon"
for builder in "$build_deb" "$build_rpm" "$build_remote_deb" "$build_remote_rpm"; do
  require_text "$builder" "pinned-mnemosyne-package-sources.sh"
  require_text "$builder" "das_package_configure_pinned_mnemosyne_sources"
done
require_text "$pinned_sources" 'git -c safe.directory="$checkout" -C "$checkout" status --porcelain'
require_text "$pinned_sources" 'command -v git'
require_text "$pinned_sources" 'das_package_write_pinned_dependency_provenance'
require_text "$pinned_sources" 'DAS_PACKAGE_PROXENOS_REVISION'
require_text "$pinned_sources" 'DAS_PACKAGE_THESAUROPHYLAX_REVISION'
require_text "$pinned_sources" 'mnemosyne.dasobjectstore.package-dependencies.v2'
require_text "$repo_root/Cargo.toml" 'prosopikon-core = { version = "=0.47.0", git = "https://github.com/sagrudd/prosopikon.git", rev = '
require_text "$repo_root/Cargo.toml" 'prosopikon-yew = { version = "=0.4.0", git = "https://github.com/sagrudd/prosopikon.git", rev = '
require_text "$repo_root/Cargo.toml" 'proxenos = { version = "='
require_absent "$repo_root/Cargo.toml" '[patch."https://github.com/sagrudd/pistis.git"]'
require_text "$repo_root/Cargo.toml" 'pistis-canonical = { git = "https://github.com/sagrudd/pistis.git", rev = '
require_text "$build_deb" 'das_package_write_pinned_dependency_provenance'
require_text "$build_rpm" 'das_package_write_pinned_dependency_provenance'
require_text "$build_remote_deb" 'das_package_write_pinned_dependency_provenance'
require_text "$build_remote_rpm" 'das_package_write_pinned_dependency_provenance'
"$pinned_sources_test" "$pinned_sources"
require_text "$build_deb" "cargo build --release --locked -p dasobjectstore-remote"
require_text "$build_deb" "dpkg-deb is required to build the DASObjectStore Debian package."
require_text "$build_deb" '"$cargo_target_dir/release/dasobjectstored"'
require_text "$build_deb" '"$cargo_target_dir/release/dasobjectstore-remote"'
require_text "$build_deb" '"$cargo_target_dir/release/dasobjectstore-r237-bootstrap-observer"'
require_text "$build_deb" 'packaging/web/prepare-web-dist.sh'
require_text "$build_deb" 'lib/systemd/system/dasobjectstored.service'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-server.service'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-source-access.service'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-source-access.path'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-control.slice'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-storage.slice'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-authority-retirement.service'
require_text "$build_deb" 'usr/libexec/dasobjectstore/dasobjectstore-authority-retirement'
require_text "$build_deb" 'usr/libexec/dasobjectstore/dasobjectstore-authority-retirement-finalize'
require_text "$build_deb" 'opt/dasobjectstore/config.json'
require_text "$build_deb" 'opt/dasobjectstore/web'
require_text "$build_deb" 'usr/lib/sysusers.d/dasobjectstore.conf'
require_text "$build_deb" 'usr/lib/tmpfiles.d/dasobjectstore.conf'
require_text "$build_deb" 'usr/libexec/dasobjectstore/gnostikon-workflow-control'
require_text "$build_deb" 'usr/libexec/dasobjectstore/prepare-external-mount-traversal'
require_text "$build_deb" 'usr/libexec/dasobjectstore/prepare-monas-managed-root-traversal'
require_text "$build_deb" 'usr/libexec/dasobjectstore/configure-external-mount-policy'
require_text "$build_deb" 'usr/libexec/dasobjectstore/manage-monas-access-boundary'
require_text "$build_deb" 'usr/libexec/dasobjectstore/verify-managed-storage-mounts'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-storage-ready.service'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-garage.service'
require_text "$build_deb" 'packaging/custody-review-assets.sh'
require_text "$build_deb" 'das_stage_custody_review_assets "$build_root"'
require_text "$build_deb" 'etc/dasobjectstore/managed-storage.v1.json'
require_text "$build_deb" 'DEBIAN/postinst'
require_text "$build_deb" "'/opt/dasobjectstore/config.json' >\"\$build_root/DEBIAN/conffiles\""
require_text "$build_deb" 'DEBIAN/prerm'
require_text "$build_deb" 'DEBIAN/postrm'
require_text "$build_deb" 'Depends: ca-certificates, openssh-client, acl, mergerfs, nfs-kernel-server, python3, quota, smartmontools, udisks2, docker.io | docker-ce, docker-buildx | docker-buildx-plugin'
require_text "$build_deb" 'etc/dasobjectstore-remote/site-trust-sources.d'
require_text "$build_deb" 'migrate-monas-integrated-config'
require_text "$build_rpm" 'migrate-monas-integrated-config'
require_text "$build_rpm" 'manage-monas-access-boundary'
require_text "$build_rpm" '"$cargo_target_dir/release/dasobjectstore-r237-bootstrap-observer"'
for builder in "$build_deb" "$build_rpm"; do
  require_absent "$builder" 'dasobjectstore-r237-bootstrap-observer.service'
  require_absent "$builder" 'dasobjectstore-r237-bootstrap-observer.socket'
  require_absent "$builder" 'dasobjectstore-r237-bootstrap-observer.json'
  require_absent "$builder" 'dasobjectstore-r237-bootstrap-observer.conf'
  require_absent "$builder" 'sudo dasobjectstore-r237-bootstrap-observer'
  require_absent "$builder" 'mnemosyne-r237-custody-marker'
  require_absent "$builder" 'r237-bootstrap-observer-credential'
done
require_text "$build_rpm" '/usr/libexec/dasobjectstore/verify-managed-storage-mounts'
require_text "$build_rpm" '/usr/lib/systemd/system/dasobjectstore-storage-ready.service'
require_text "$build_rpm" '/usr/lib/systemd/system/dasobjectstore-garage.service'
require_text "$build_rpm" 'packaging/custody-review-assets.sh'
require_text "$build_rpm" 'das_stage_custody_review_assets "$payload_root"'
require_text "$build_rpm" '%doc /usr/share/doc/dasobjectstore/custody-review'
require_text "$build_rpm" '/etc/dasobjectstore/managed-storage.v1.json'
require_text "$build_deb" 'Provides: dasobjectstore-remote'
require_text "$build_deb" 'Conflicts: dasobjectstore-remote'
require_text "$build_deb" 'Replaces: dasobjectstore-remote'
require_text "$workspace_host_config" '"aggregate_root": "/srv/dasobjectstore/workspaces"'
require_text "$workspace_host_config" '"live_metadata_path": "/srv/dasobjectstore/ssd/.dasobjectstore/live.sqlite"'
require_text "$workspace_host_config" '"nfs_clients": {}'
require_text "$postinst" 'ensure_workspace_aggregate_config'
require_text "$postinst" 'workspace_aggregate_root="$managed_root/workspaces"'
require_text "$build_deb" '"$cargo_target_dir/release/dasobjectstore-workspace-host"'
require_text "$build_deb" 'lib/systemd/system/dasobjectstore-workspace-host.socket'
require_text "$build_deb" 'Recommends: awscli'
require_text "$build_rpm" 'Requires:       udisks2'
require_text "$build_rpm" 'Requires:       smartmontools'
require_text "$build_rpm" '/usr/libexec/dasobjectstore/configure-external-mount-policy'
require_text "$build_rpm" '/usr/libexec/dasobjectstore/prepare-monas-managed-root-traversal'
require_text "$build_rpm" '/usr/lib/systemd/system/dasobjectstore-source-access.path'
require_text "$build_rpm" '/usr/lib/systemd/system/dasobjectstore-control.slice'
require_text "$build_rpm" '/usr/lib/systemd/system/dasobjectstore-storage.slice'
require_text "$build_rpm" '/usr/lib/systemd/system/dasobjectstore-authority-retirement.service'
require_text "$build_rpm" '/usr/libexec/dasobjectstore/dasobjectstore-authority-retirement'
require_text "$build_rpm" '/usr/libexec/dasobjectstore/dasobjectstore-authority-retirement-finalize'
require_text "$build_rpm" '%preun'
require_text "$build_rpm" '%postun'
require_text "$build_rpm" 'RPM removal never authorizes data'
require_text "$build_deb" 'X-DASObjectStore-Build-Depends: rustc, cargo, trunk, wasm32-unknown-unknown, clang, libclang-dev, dpkg, docker-buildx'
require_text "$build_deb" 'sudo apt-get install clang libclang-dev'
require_text "$repo_root/Makefile" 'gnostikon'
require_text "$repo_root/Makefile" 'report-provider'
require_text "$repo_root/Makefile" 'grammateus_report_provider'
require_text "$reporting_wrapper" 'render-report-pdf'
require_text "$reporting_wrapper" 'prewarm-report-provider'
require_text "$reporting_wrapper" 'verify_container_runtime_access'
require_text "$reporting_wrapper" 'grammateus_report_provider install'
require_text "$reporting_wrapper" 'sudo usermod -aG docker dasobjectstore'
require_text "$reporting_wrapper" 'grammateus_markdown_pdf'
require_text "$reporting_wrapper" 'docker_args=(run --rm'

require_text "$build_rpm" "rpmbuild"
require_text "$build_rpm" "cargo build --release --locked --no-default-features -p dasobjectstore-daemon"
require_text "$build_rpm" "cargo build --release --locked -p dasobjectstore-remote"
require_text "$build_rpm" "cargo build --release --locked -p dasobjectstore-workspace-host"
require_text "$build_rpm" 'Requires:       quota'
require_text "$build_rpm" 'Requires:       mergerfs'
require_text "$build_rpm" 'Requires:       nfs-utils'
require_text "$build_rpm" '/usr/lib/systemd/system/dasobjectstore-workspace-host.socket'
require_text "$build_rpm" '"$cargo_target_dir/release/dasobjectstored"'
require_text "$build_rpm" '"$cargo_target_dir/release/dasobjectstore-remote"'
require_text "$build_rpm" 'packaging/web/prepare-web-dist.sh'
require_text "$build_rpm" 'usr/lib/systemd/system/dasobjectstored.service'
require_text "$build_rpm" 'usr/lib/sysusers.d/dasobjectstore.conf'
require_text "$build_rpm" 'usr/lib/tmpfiles.d/dasobjectstore.conf'
require_text "$build_rpm" 'systemd-sysusers /usr/lib/sysusers.d/dasobjectstore.conf'
require_text "$build_rpm" 'systemd-tmpfiles --create /usr/lib/tmpfiles.d/dasobjectstore.conf'
require_text "$build_rpm" 'install -d -o "\$service_user" -g "\$service_group" -m 0750 /var/lib/dasobjectstore/report-rebuild'
require_text "$build_rpm" 'install -d -o "\$service_user" -g "\$service_group" -m 0700 /var/lib/dasobjectstore/object-service'
require_text "$build_rpm" 'install -d -o "\$service_user" -g "\$service_group" -m 0750 /var/lib/dasobjectstore/telemetry'
require_text "$build_rpm" '/usr/libexec/dasobjectstore/gnostikon-workflow-control'
require_text "$build_rpm" 'prewarm-report-provider'
require_text "$build_rpm" 'grammateus_report_provider install --image grammateus/report:0.8.1'
require_text "$build_rpm" 'repair_marked_managed_tree()'
require_text "$build_rpm" 'profile'
require_text "$build_rpm" 'namespace marker is missing'
require_text "$build_rpm" 'ensure_profile_layout()'
require_text "$build_rpm" 'if [ ! -e "\$root/ssd" ]; then'
require_text "$build_rpm" 'repair_marked_managed_tree "\$managed_root/ssd"'
require_text "$build_rpm" '%global debug_package %{nil}'
require_text "$build_rpm" 'BuildRequires:  clang'
require_text "$build_rpm" 'BuildRequires:  clang-devel'
require_text "$build_rpm" 'usermod -aG docker "\$service_user"'
require_text "$build_rpm" 'admin_group="dasobjectstore-admin"'
require_text "$build_rpm" 'usermod -aG "\$admin_group" "\$service_user"'
require_text "$build_rpm" 'Requires:       /usr/bin/docker'
require_text "$build_rpm" 'Requires:       docker-buildx-plugin'
require_text "$build_rpm" 'Requires:       openssh-clients'
require_text "$build_rpm" '/etc/dasobjectstore-remote/site-trust-sources.d'
require_text "$build_rpm" 'Recommends:      awscli'
require_text "$build_rpm" 'sudo dnf install cargo rust clang clang-devel'

require_text "$build_remote_deb" "cargo build --release --locked -p dasobjectstore-remote"
require_text "$build_remote_deb" "dpkg-deb is required to build the DASObjectStore remote Debian package."
require_file "$cargo_target_dir_helper"
require_text "$build_remote_deb" 'packaging/cargo-target-dir.sh'
require_text "$build_remote_deb" 'das_cargo_target_dir'
require_text "$build_remote_deb" '"$cargo_target_dir/$cargo_target/release/dasobjectstore-remote"'
require_text "$build_remote_deb" 'docs/user/remote-client.rst'
require_text "$build_remote_deb" 'docs/contracts/remote-site-trust-provisioning-v1.md'
require_text "$build_remote_deb" 'docs/schemas/dasobjectstore.remote-site-trust-source.v1.schema.json'
require_text "$build_remote_deb" 'etc/dasobjectstore-remote/site-trust-sources.d'
require_text "$build_remote_deb" 'Depends: ca-certificates, openssh-client'
require_text "$build_remote_deb" 'Package: $package_name'
require_text "$build_remote_deb" 'Suggests: awscli'

require_text "$build_remote_rpm" "rpmbuild is required to build the DASObjectStore remote RPM."
require_text "$build_remote_rpm" "cargo build --release --locked -p dasobjectstore-remote"
require_text "$build_remote_rpm" 'packaging/cargo-target-dir.sh'
require_text "$build_remote_rpm" 'das_cargo_target_dir'
require_text "$build_remote_rpm" '"$cargo_target_dir/release/dasobjectstore-remote"'
require_text "$build_remote_rpm" 'docs/user/remote-client.rst'
require_text "$build_remote_rpm" 'docs/contracts/remote-site-trust-provisioning-v1.md'
require_text "$build_remote_rpm" 'docs/schemas/dasobjectstore.remote-site-trust-source.v1.schema.json'
require_text "$build_remote_rpm" '/etc/dasobjectstore-remote/site-trust-sources.d'
require_text "$build_remote_rpm" 'Requires:       openssh-clients'
require_text "$build_remote_rpm" '/usr/bin/dasobjectstore-remote'
require_text "$build_remote_rpm" 'Recommends:      awscli'
require_absent "$build_deb" 'development-self-signing'
require_absent "$build_rpm" 'development-self-signing'
require_absent "$build_remote_deb" 'development-self-signing'
require_absent "$build_remote_rpm" 'development-self-signing'

require_text "$prepare_web_dist" "trunk build --release"
require_text "$prepare_web_dist" "DASOBJECTSTORE_PREBUILT_WEB_DIST"
require_text "$prepare_web_dist" "must be an absolute path"
require_text "$prepare_web_dist" "wasm32-unknown-unknown"
require_text "$prepare_web_dist" "validate_prosopikon_checkout"
require_text "$prepare_web_dist" "prosopikon-core must expose the auth feature"

require_absent "$build_deb" 'dasobjectstore-local-auth-helper'
require_absent "$build_deb" 'dasobjectstore-auth-migrate'
require_absent "$build_deb" 'pam.d/dasobjectstore'
require_absent "$build_deb" 'libpam0g'
require_absent "$build_rpm" 'dasobjectstore-local-auth-helper'
require_absent "$build_rpm" 'dasobjectstore-auth-migrate'
require_absent "$build_rpm" 'pam.d/dasobjectstore'
require_absent "$build_rpm" 'pam-devel'
require_absent "$postinst" 'dasobjectstore-local-auth-helper'
require_text "$prepare_web_dist" "*.wasm"
require_text "$prepare_web_dist" "--allow-fallback"
require_text "$prepare_web_dist" "target/web-fallback/dist"
require_text "$build_deb" "validate-package-auth-content.sh"
require_text "$build_rpm" "validate-package-auth-content.sh"
require_text "$build_rpm" 'install -d -o root -g "\$service_group" -m 0750 /opt/dasobjectstore'
require_text "$build_rpm" '--define "_build_id_links none"'
require_text "$postinst" 'install -d -o root -g "$service_group" -m 0750 "$product_root"'
require_text "$postinst" 'ensure_owned_dir "$product_root/tls" 0750'
require_text "$build_remote_deb" "validate-package-auth-content.sh"
require_text "$build_remote_rpm" "validate-package-auth-content.sh"
