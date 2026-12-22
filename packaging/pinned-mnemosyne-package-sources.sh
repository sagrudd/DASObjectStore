#!/usr/bin/env bash
# shellcheck shell=bash

# The workspace patches private Mnemosyne dependencies to sibling checkouts.
# Release package builds must prove the checked-out revisions rather than
# silently accepting whatever a developer happens to have locally.
das_package_configure_pinned_mnemosyne_sources() {
  local repo_root="$1"
  local workspace_root prosopikon_root pistis_root proxenos_root thesaurophylax_root
  local prosopikon_revision prosopikon_thesaurophylax_revision
  local proxenos_version proxenos_revision
  local thesaurophylax_version thesaurophylax_revision pistis_revisions
  local proxenos_contract thesaurophylax_contract

  if ! command -v git >/dev/null 2>&1; then
    printf 'DASObjectStore package build requires git to verify pinned Mnemosyne sources\n' >&2
    return 1
  fi

  workspace_root="$(cd "$repo_root/.." && pwd)"
  prosopikon_root="$workspace_root/prosopikon"
  pistis_root="$workspace_root/pistis"
  proxenos_root="$workspace_root/proxenos"
  thesaurophylax_root="$workspace_root/thesaurophylax"
  prosopikon_revision="$(sed -n 's/^prosopikon-core = { version = "=0\.47\.0", git = "https:\/\/github.com\/sagrudd\/prosopikon.git", rev = "\([0-9a-f]\{40\}\)" }$/\1/p' "$repo_root/Cargo.toml")"
  proxenos_contract="$(sed -n 's/^proxenos = { version = "=\([0-9][0-9.]*\)", git = "https:\/\/github.com\/sagrudd\/proxenos.git", rev = "\([0-9a-f]\{40\}\)" }$/\1 \2/p' "$repo_root/Cargo.toml")"

  if [[ ! "$prosopikon_revision" =~ ^[0-9a-f]{40}$ ]]; then
    printf 'DASObjectStore package build requires one exact Prosopikon revision in Cargo.toml\n' >&2
    return 1
  fi
  if [[ "$(printf '%s\n' "$proxenos_contract" | sed '/^$/d' | wc -l | tr -d ' ')" != "1" ]]; then
    printf 'DASObjectStore package build requires one exact Proxenos version and revision in Cargo.toml\n' >&2
    return 1
  fi
  read -r proxenos_version proxenos_revision <<<"$proxenos_contract"
  if [[ ! "$proxenos_version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ || ! "$proxenos_revision" =~ ^[0-9a-f]{40}$ ]]; then
    printf 'DASObjectStore package build requires one valid exact Proxenos version and revision in Cargo.toml\n' >&2
    return 1
  fi

  thesaurophylax_contract="$(sed -n 's/^thesaurophylax-api = { version = "=\([0-9][0-9.]*\)", git = "https:\/\/github.com\/sagrudd\/thesaurophylax.git", rev = "\([0-9a-f]\{40\}\)" }$/\1 \2/p' "$proxenos_root/Cargo.toml" 2>/dev/null)"
  if [[ "$(printf '%s\n' "$thesaurophylax_contract" | sed '/^$/d' | wc -l | tr -d ' ')" != "1" ]]; then
    printf 'DASObjectStore package build requires one exact Thesaurophylax version and revision in sibling Proxenos\n' >&2
    return 1
  fi
  read -r thesaurophylax_version thesaurophylax_revision <<<"$thesaurophylax_contract"
  if [[ ! "$thesaurophylax_version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ || ! "$thesaurophylax_revision" =~ ^[0-9a-f]{40}$ ]]; then
    printf 'DASObjectStore package build requires one valid exact Thesaurophylax version and revision in sibling Proxenos\n' >&2
    return 1
  fi

  prosopikon_thesaurophylax_revision="$(sed -n '/^thesaurophylax-api = {/!d; /https:\/\/github.com\/sagrudd\/thesaurophylax\.git/!d; s/.*rev = "\([0-9a-f]\{40\}\)".*/\1/p' "$prosopikon_root/crates/prosopikon-core/Cargo.toml" 2>/dev/null | sort -u)"
  if [[ "$(printf '%s\n' "$prosopikon_thesaurophylax_revision" | sed '/^$/d' | wc -l | tr -d ' ')" != "1" || ! "$prosopikon_thesaurophylax_revision" =~ ^[0-9a-f]{40}$ ]]; then
    printf 'DASObjectStore package build requires one exact Thesaurophylax revision in pinned Prosopikon\n' >&2
    return 1
  fi

  pistis_revisions="$(awk -F 'rev = "' '/^pistis-(canonical|cose|crypto|protocol) = \{ git = "https:\/\/github.com\/sagrudd\/pistis.git", rev = "/ { split($2, value, "\""); print value[1] }' "$prosopikon_root/Cargo.toml" 2>/dev/null | sort -u)"
  if [[ "$(printf '%s\n' "$pistis_revisions" | sed '/^$/d' | wc -l | tr -d ' ')" != "1" || ! "$pistis_revisions" =~ ^[0-9a-f]{40}$ ]]; then
    printf 'DASObjectStore package build requires one exact Pistis revision in sibling Prosopikon\n' >&2
    return 1
  fi

  das_require_clean_pinned_checkout "$prosopikon_root" "$prosopikon_revision" "Prosopikon" || return 1
  das_require_clean_pinned_checkout "$pistis_root" "$pistis_revisions" "Pistis" || return 1
  das_require_clean_pinned_checkout "$proxenos_root" "$proxenos_revision" "Proxenos" || return 1
  das_require_clean_pinned_checkout "$thesaurophylax_root" "$thesaurophylax_revision" "Thesaurophylax" || return 1
  das_require_locked_git_package "$repo_root/Cargo.lock" "proxenos" "$proxenos_version" "$proxenos_revision" "Proxenos" || return 1
  das_require_locked_thesaurophylax_closure \
    "$repo_root/Cargo.lock" "$thesaurophylax_version" "$thesaurophylax_revision" \
    "$prosopikon_thesaurophylax_revision" || return 1
  export DAS_PACKAGE_PROSOPIKON_REVISION="$prosopikon_revision"
  export DAS_PACKAGE_PISTIS_REVISION="$pistis_revisions"
  export DAS_PACKAGE_PROXENOS_REVISION="$proxenos_revision"
  export DAS_PACKAGE_THESAUROPHYLAX_REVISION="$thesaurophylax_revision"
}

# Only the ordinary appliance RPM calls this after its native coordinate gate.
# Terraform remains the selector and holds the exclusive witness workspace.
das_package_configure_ordinary_rpm_sources() {
  local repo_root="$1" workspace_root pins name status
  local prosopikon_revision pistis_revision proxenos_version proxenos_revision
  local thesaurophylax_version thesaurophylax_revision
  workspace_root="$(cd "$repo_root/.." && pwd)" || return 1
  if ! git -C "$repo_root" diff HEAD --quiet -- Cargo.toml Cargo.lock; then
    printf >&2 'DAS ordinary RPM requires the selected committed manifest and standalone lock.\n'
    return 1
  fi
  if [[ ! -x /usr/bin/python3.12 ]]; then
    printf >&2 'DAS ordinary RPM witness requires /usr/bin/python3.12.\n'
    return 1
  fi
  pins="$(/usr/bin/python3.12 -I "$repo_root/packaging/ordinary-rpm-witness-pins.py" "$repo_root")" || return 1
  read -r prosopikon_revision pistis_revision proxenos_version proxenos_revision \
    thesaurophylax_version thesaurophylax_revision <<<"$pins"
  for name in prosopikon pistis proxenos thesaurophylax; do
    status="$(git -c safe.directory="$workspace_root/$name" -C "$workspace_root/$name" status --porcelain)" || return 1
    if [[ -n "$status" ]]; then
      printf >&2 'DAS ordinary RPM requires a clean staged %s checkout.\n' "$name"
      return 1
    fi
  done
  das_require_clean_pinned_checkout "$workspace_root/prosopikon" "$prosopikon_revision" "Prosopikon" || return 1
  das_require_clean_pinned_checkout "$workspace_root/pistis" "$pistis_revision" "Pistis" || return 1
  das_require_clean_pinned_checkout "$workspace_root/proxenos" "$proxenos_revision" "Proxenos" || return 1
  das_require_clean_pinned_checkout "$workspace_root/thesaurophylax" "$thesaurophylax_revision" "Thesaurophylax" || return 1
  das_require_locked_git_package "$repo_root/Cargo.lock" "proxenos" "$proxenos_version" "$proxenos_revision" "Proxenos" || return 1
  das_require_locked_thesaurophylax_closure "$repo_root/Cargo.lock" "$thesaurophylax_version" \
    "$thesaurophylax_revision" "$thesaurophylax_revision" || return 1
  export DAS_PACKAGE_PROSOPIKON_REVISION="$prosopikon_revision"
  export DAS_PACKAGE_PISTIS_REVISION="$pistis_revision"
  export DAS_PACKAGE_PROXENOS_REVISION="$proxenos_revision"
  export DAS_PACKAGE_THESAUROPHYLAX_REVISION="$thesaurophylax_revision"
}

das_require_locked_git_package() {
  local lockfile="$1" package_name="$2" expected_version="$3" expected_revision="$4" label="$5"
  local expected_source actual_records

  if [[ ! -f "$lockfile" ]]; then
    printf 'DASObjectStore package build requires Cargo.lock to verify %s closure\n' "$label" >&2
    return 1
  fi
  case "$package_name" in
    proxenos)
      expected_source="git+https://github.com/sagrudd/proxenos.git?rev=${expected_revision}#${expected_revision}"
      ;;
    thesaurophylax-*)
      expected_source="git+https://github.com/sagrudd/thesaurophylax.git?rev=${expected_revision}#${expected_revision}"
      ;;
    *)
      printf 'DASObjectStore package build cannot verify unknown custody package %s\n' "$package_name" >&2
      return 1
      ;;
  esac

  actual_records="$(awk -v package_name="$package_name" '
    function emit() {
      if (name == package_name) {
        print version "|" source
      }
    }
    /^\[\[package\]\]$/ {
      emit()
      name = ""
      version = ""
      source = ""
      next
    }
    /^name = "/ {
      name = $0
      sub(/^name = "/, "", name)
      sub(/"$/, "", name)
      next
    }
    /^version = "/ {
      version = $0
      sub(/^version = "/, "", version)
      sub(/"$/, "", version)
      next
    }
    /^source = "/ {
      source = $0
      sub(/^source = "/, "", source)
      sub(/"$/, "", source)
    }
    END { emit() }
  ' "$lockfile")"
  if [[ "$(printf '%s\n' "$actual_records" | awk -F '|' -v expected="${expected_version}|${expected_source}" '$0 == expected { count++ } END { print count + 0 }')" != "1" || ("$package_name" == "proxenos" && "$(printf '%s\n' "$actual_records" | sed '/^$/d' | wc -l | tr -d ' ')" != "1") ]]; then
    printf 'DASObjectStore package build requires locked %s %s at %s; found %s\n' \
      "$label" "$expected_version" "$expected_revision" "${actual_records:-unresolved}" >&2
    return 1
  fi
}

das_require_locked_thesaurophylax_closure() {
  local lockfile="$1" proxenos_version="$2" proxenos_revision="$3" prosopikon_revision="$4"
  local status

  status="$(awk -v proxenos_version="$proxenos_version" -v proxenos_revision="$proxenos_revision" -v prosopikon_revision="$prosopikon_revision" '
    function emit() {
      if (name !~ /^thesaurophylax-/) return
      total++
      prox_source = "git+https://github.com/sagrudd/thesaurophylax.git?rev=" proxenos_revision "#" proxenos_revision
      pros_source = "git+https://github.com/sagrudd/thesaurophylax.git?rev=" prosopikon_revision "#" prosopikon_revision
      shared_revision = (proxenos_revision == prosopikon_revision)
      key = name "|" source
      if ((name == "thesaurophylax-api" || name == "thesaurophylax-core" || name == "thesaurophylax-policy") && (source == prox_source || source == pros_source)) {
        seen[key]++
        if (source == prox_source && version != proxenos_version) invalid = 1
        if (source == pros_source) {
          if (prosopikon_version == "") prosopikon_version = version
          else if (prosopikon_version != version) invalid = 1
        }
      } else if (name == "thesaurophylax-store" && source == prox_source) {
        seen[key]++
        if (version != proxenos_version) invalid = 1
      } else {
        invalid = 1
      }
    }
    /^\[\[package\]\]$/ { emit(); name = ""; version = ""; source = ""; next }
    /^name = "/ { name = $0; sub(/^name = "/, "", name); sub(/"$/, "", name); next }
    /^version = "/ { version = $0; sub(/^version = "/, "", version); sub(/"$/, "", version); next }
    /^source = "/ { source = $0; sub(/^source = "/, "", source); sub(/"$/, "", source) }
    END {
      emit()
      # Cargo.lock contains packages reachable from the application workspace,
      # not every package defined by either supplier repository. The store
      # crate is therefore optional; when present it must use the exact
      # Proxenos supplier revision.
      expected = shared_revision ? 3 : 6
      for (package in seen) if (seen[package] != 1) invalid = 1
      if (seen["thesaurophylax-api|git+https://github.com/sagrudd/thesaurophylax.git?rev=" proxenos_revision "#" proxenos_revision] != 1) invalid = 1
      if (seen["thesaurophylax-core|git+https://github.com/sagrudd/thesaurophylax.git?rev=" proxenos_revision "#" proxenos_revision] != 1) invalid = 1
      if (seen["thesaurophylax-policy|git+https://github.com/sagrudd/thesaurophylax.git?rev=" proxenos_revision "#" proxenos_revision] != 1) invalid = 1
      store_key = "thesaurophylax-store|git+https://github.com/sagrudd/thesaurophylax.git?rev=" proxenos_revision "#" proxenos_revision
      if (seen[store_key] && seen[store_key] != 1) invalid = 1
      if (!shared_revision) {
        if (seen["thesaurophylax-api|git+https://github.com/sagrudd/thesaurophylax.git?rev=" prosopikon_revision "#" prosopikon_revision] != 1) invalid = 1
        if (seen["thesaurophylax-core|git+https://github.com/sagrudd/thesaurophylax.git?rev=" prosopikon_revision "#" prosopikon_revision] != 1) invalid = 1
        if (seen["thesaurophylax-policy|git+https://github.com/sagrudd/thesaurophylax.git?rev=" prosopikon_revision "#" prosopikon_revision] != 1) invalid = 1
      }
      if ((total != expected && total != expected + 1) || invalid) exit 1
      if (total == expected + 1 && seen[store_key] != 1) exit 1
      print "ok"
    }
  ' "$lockfile" 2>/dev/null)" || {
    printf 'DASObjectStore package build requires the exact Thesaurophylax lock closure for Proxenos and Prosopikon\n' >&2
    return 1
  }
  [[ "$status" == "ok" ]]
}

das_require_clean_pinned_checkout() {
  local checkout="$1" expected_revision="$2" label="$3" actual_revision

  if [[ ! -f "$checkout/Cargo.toml" ]]; then
    printf 'DASObjectStore package build requires sibling %s checkout: %s\n' "$label" "$checkout" >&2
    return 1
  fi
  # Isolated container builders commonly mount source owned by the invoking
  # host user. Scope Git's safe-directory exception to this verified path;
  # do not weaken the builder's global Git configuration.
  actual_revision="$(git -c safe.directory="$checkout" -C "$checkout" rev-parse HEAD 2>/dev/null || true)"
  if [[ "$actual_revision" != "$expected_revision" ]]; then
    printf 'DASObjectStore package build requires %s at %s, found %s\n' "$label" "$expected_revision" "${actual_revision:-unresolved}" >&2
    return 1
  fi
  if [[ -n "$(git -c safe.directory="$checkout" -C "$checkout" status --porcelain 2>/dev/null)" ]]; then
    printf 'DASObjectStore package build requires a clean %s checkout: %s\n' "$label" "$checkout" >&2
    return 1
  fi
}

das_package_write_pinned_dependency_provenance() {
  local package_path="$1"
  printf '{"schema":"mnemosyne.dasobjectstore.package-dependencies.v2","prosopikon_revision":"%s","pistis_revision":"%s","proxenos_revision":"%s","thesaurophylax_revision":"%s"}\n' \
    "$DAS_PACKAGE_PROSOPIKON_REVISION" "$DAS_PACKAGE_PISTIS_REVISION" \
    "$DAS_PACKAGE_PROXENOS_REVISION" "$DAS_PACKAGE_THESAUROPHYLAX_REVISION" >"$package_path.dependencies.json"
}
