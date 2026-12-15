# Changelog

## 0.188.15

- Use Prosopikon Core 0.47.2 and Yew 0.4.0 from the same Git revision and update the Linux Rustix dependency to 1.1.6.

## 0.188.14

- Publish the live DAS HTTP plug-in socket to the existing Monas service group so the admitted DAS product route can open.
- Register verified first-install SSD and HDD roles in an empty bootstrap pool so the daemon can report readiness.

## 0.188.13

- Keep packaged application files under a root-owned directory and keep the TLS state writable by DAS.
- Omit generated build-ID links from appliance RPMs while preserving the ELF build IDs.

## 0.188.12

- Initialize the store registry and grant daemon read access to the manifest during fresh managed-storage bootstrap. Existing registries are retained.

## 0.188.11 - Unreleased

- Bind background holds to the existing typed Pistis subject and packaged host peer.

## 0.188.10 - Unreleased

- Add a time-limited maintenance hold for recurring daemon background work.

## 0.188.9 - Unreleased

- Read the newest numbered release heading when checking the package version, including headings without a date or description.

## 0.188.8 - initialize appliance identity before daemon startup

- Initialize the existing create-once appliance identity under the DAS service
  account before publishing it and starting the managed storage daemon.
- Preserve existing identity records and fail closed on invalid state.

## 0.188.7 - validate reachable supplier lock closure

- Accept Cargo.lock files containing the exact reachable Thesaurophylax API,
  core, and policy records when the supplier store crate is unused. Continue to
  validate an optional store record when present and reject stale, unexpected,
  or duplicate supplier entries.

## 0.188.6 - accept one shared supplier source record

- Correct the deduplicated Thesaurophylax lock-closure guard so identical
  Proxenos and Prosopikon revisions count their shared store record once.
- Add regression coverage for accepting the shared closure and rejecting a
  duplicate record.

## 0.188.5 - accept deduplicated supplier lock closure

- Accept the exact Cargo.lock closure when Proxenos and Prosopikon pin the
  same Thesaurophylax revision, while retaining strict checks for distinct
  revisions and unexpected package edges.

## 0.188.4 - accept valid supplier manifest field ordering

- Read the exact Thesaurophylax revision from Prosopikon manifests regardless
  of the ordering of valid Cargo dependency fields.
- Keep requiring one exact supplier revision and the matching locked source
  closure.

## 0.188.3 - align current Monas supplier source graph

- Align Proxenos to 0.70.7, Prosopikon Core to 0.47.0, and direct Pistis
  canonical source to protected-main `e80a54a`; regenerate the locked graph.
- Advance all workspace crates and the product/plugin identity metadata to
  0.188.3. No stored format, wire contract, or custody behavior changes.
- Bind the Phoreus source-candidate compatibility check to this 0.188.3
  candidate while preserving its independently versioned 0.186.39 range.
- This source candidate remains subject to exact-head review, dependency and
  security qualification, Kanon coordination, and consumer validation.

## 0.188.2 - maintain P-256 dependency

- Move DASObjectStore's direct P-256 consumer to 0.14.0 and update low-S
  receipt verification for the new API. Preserve rejection of non-normalized
  signatures and canonical compressed public keys.
- Refresh the product manifest and packaged plugin descriptor to 0.188.2 so
  installed identity matches the source and RPM metadata.
- This source candidate remains subject to Kanon coordination, complete
  dependency-graph review, native checks and package qualification.

## 0.188.1 - RPM payload manifest correction

- Include the staged plugin process descriptor and managed-root traversal helper in the RPM file list. This patch corrects the package payload for the 0.188.0 first-install storage bootstrap candidate; it does not change bootstrap behavior.

## 0.188.0 — first-install storage bootstrap candidate

- Add a root-only, one-shot daemon bootstrap path that prepares only two
  explicitly selected, signature-free whole devices, initializes the SSD pool
  metadata, writes UUID-backed mounts and the storage manifest, then starts the
  fail-closed storage readiness verifier and daemon. A root-owned journal binds
  resume to the original device identities, requires a separate explicit
  confirmation before retrying an interrupted format, and keeps a completed
  invocation from formatting again. It also verifies protected `/etc/fstab`
  identity and contents before replacing managed entries, takes an exclusive
  bootstrap lock, and revalidates device identities before each media command.
  Each device must be at least 1 GiB. This is a source candidate; Kanon
  successor resolution, independent review, package acceptance, and installed
  first-install validation remain pending.

## 0.187.1 — compatible source patch

- Select normal Prosopikon `d13523430fbc7443bd73490207d33ac884c17972` (core 0.39.0, Yew 0.4.0) so the public current-actor adapter shares the same Rust type identity as Monas 0.142. Preserve actor verification, wire formats, storage and crypto behavior.
- Align all workspace version constraints, packaged product and process descriptors, source-pin fixtures and web preparation. The local Docker builder selects Rust 1.90 for the supplier’s declared minimum version.
- Preserve the genuine resolver-generated lock and all 450 registry coordinates/checksums. Full native Rust 1.94 default tests passed (2,612; 47 harnesses) and all-feature tests passed (2,617; 47 harnesses), each with two ignored tests; both prior failure cases passed. Applicable strict lint, Rust 1.90 support, private documentation and nine frontend/security gates retain their verified scope. The earlier failed phases remain historical failures. No package installation, runtime origin or release readiness is claimed. Source allocation: [Kanon #749](https://github.com/sagrudd/kanon/pull/749#issuecomment-6116576221).

## 0.187.0

- Bind internal workspace dependencies to 0.187.0 and review ISC coverage for the existing TLS dependencies while retaining their licence and notice obligations. Preserve browser state and callback behavior while repairing the complete strict WASM lint inventory.

- Bind Pistis contracts to qualified source `ef00ff34efbb9cfeac9298c9c77f1dc9694162cd` and Prosopikon core 0.38.1/Yew 0.3.1 to normal merged source `37e3b1a418779ee6868d121600a54c8d948d617a`. Preserve historical packaging fixtures and require a fresh resolved graph, native checks and the actual typed browser integration test before source acceptance.

- Carry the owned Yew, Yew macro and Tokise CSR source dependencies at the workspace root so downstream resolution uses one framework identity. Preserve existing features; the final lockfile, complete feature matrix and browser caller qualification remain required.

- Align the SQLite consumer requirement to exact rusqlite 0.39.0 within the coordinated Kanon source transaction. Genuine lock resolution and fresh native qualification remain pending; previous code results apply to the previous dependency graph.
- Add the accepted exact-source continuity owner codec and private immutable-history/CAS adapter. Canonical request, immutable enrollment, floor, exact original retry, bounded history, conditional-conflict reconciliation, fresh clock/expiry checks and lost-ack retention are covered by synthetic source tests.
- Reserve the continuity mTLS route with an unavailable response. Installed purpose admission, independent backend policy, AWS provisioning and native transport qualification remain absent; general application mTLS and local catalogue CAS do not confer continuity authority.
- Final source coordinates require the linked Kanon binding; this preparation is not a resolved lockset, installed service or release qualification.

## 0.186.41 - Unreleased

- Use the already locked Rustls pki-types PEM APIs for the six internal
  certificate/private-key readers, preserving first-key and lazy-first-leaf
  behavior, collection order, cardinality checks and error categories.
- Remove the two direct production rustls-pemfile dependency edges and propose
  the accepted ADR-0012 axum-server 0.8.0 successor. A private shared file loader
  preserves the prior supplier's full certificate collection, full key scan,
  exactly-one successful key requirement and h2/http1.1 ALPN. The mTLS first-key
  reader remains separate. The dependency lock is pending native resolution;
  two temporary development parser oracles remain until supplier regression
  qualification. This Source proposal does not establish advisory closure,
  provider-policy compliance, package qualification or runtime acceptance.
  Native and coordinated Kanon delivery gates remain required.

## 0.186.40 - Unreleased

- Pin both Prosopikon core and Yew to
  `6c421a6e1ddaee63692e88c9b46095c652befe04` (core 0.34.0; Yew 0.1.4),
  preserving one exact Rust source identity for DASObjectStore #1 and Monas #178.
  Update the lockfile, strict source assertion, web preparation and local
  container setup together. All other supplier pins remain unchanged.
- This compatible dependency successor does not qualify packages or runtime
  installation. Downstream resolution, normal delivery gates and the linked
  Kanon binding remain separate acceptance requirements.

## 0.186.39 - Unreleased

- Rebind the Prosopikon core and Yew source to exact draft PR #92 head
  `19ea2140b99806ef3ea4cd8d9699abee19259006` (core 0.33.2; Yew 0.1.4) in
  direct dependencies, lockfile, web preparation, local container setup, and
  source-contract tests. This corrects the earlier 0.33.2 source witness without
  changing the public package version or API.
- Align the packaged plugin-process descriptor with product version 0.186.39.
  Advance the bounded Phoreus producer candidate to `>=0.186.39,<0.186.40`;
  the matching consumer and Kanon candidate rebinding remain in progress. No
  package artefact or runtime qualification is claimed.

## 0.186.38 - Superseded candidate

- Align the package source graph with the proposed Prosopikon #92 core 0.33.2
  source at `d970ba6f477518141115407e45e9fcdec0a04058`, its Yew crate at the
  same source revision, Pistis #526's proposed 0.16.1 source, and Thesaurophylax
  0.79.9; adopt Proxenos 0.62.0's store-free Site Trust readiness classifier.
  Advance the Phoreus limited-profile producer binding to contract 1.0.2 and
  the exact candidate range `>=0.186.38,<0.186.39`.
  Prosopikon #92 and Pistis #526 remain unmerged proposed inputs, and the
  downstream consumer contract remains pending owner approval. Phoreus #98 now
  proposes Monas #525 0.130.12 at `b5d84f25f8b983305c3f8bb6cdea05dcf91cf47b`
  under producer contract 1.0.8 (`>=0.130.12,<0.130.13`), paired with this
  DASObjectStore 0.186.38 candidate under binding contract 1.0.2. Draft Kanon
  #559 records that pair at candidate head
  `1b3cb1f5b552f6b0b8980283cca0a5a3cabf6115` with content digest
  `sha256:54100d6b2bb734df5f105f8a7aa6e3a0f397e03b7212de8bd76ff4b788f980a0`;
  its refreshed exports are recorded in the candidate evidence. Hosted Source
  validation and independent exact-head review remain pending, as do owner and
  release gates.
  This is source preparation only; it does not qualify a package, runtime,
  installation, or six-product lockset.

- Propose a source-only Garage service-provision plan export contract with a
  synthetic per-store action fixture. Version 1 binds complete local catalogue
  provenance but fixes provider visibility to ``unknown`` and carries no
  provider observation. No daemon/API export, Garage observation, or
  provisioning behavior is implemented by this proposal. Logical Garage key
  names are distinct from unresolved credential operands. The schema preserves
  bounded mixed-case store IDs, while unsupported path or Unicode IDs fail
  closed. Focused tests validate the fixture against Draft 2020-12 and reject
  cross-store credential and resource-action bindings.

## 0.186.36 - Unreleased

- Bound the producer-owned Phoreus limited-profile readiness contract to the
  exact 0.186.36 source candidate and bumped its compatible contract version to
  1.0.1. Existing source/API coverage allows only the preverified Monas peer to
  observe the exact ``phoreus`` store and keeps readiness path-free; this does
  not qualify a package, runtime, data path, or combined product tuple.

## 0.186.35 - Unreleased

- Publish the daemon-owned, read-only Monas readiness-observer contract for
  the exact ``phoreus`` and ``ergasterion`` profiles. The preverified peer
  remains unable to observe neighbouring or unlisted profiles, read data, or
  exercise any human, application, provisioning, or mutation authority.

## 0.186.34 - Unreleased

- Make ``dasobjectstore-remote config repair`` migrate a persisted retired
  ``local-password`` top-level authority to Pistis without changing scoped
  sessions, trust, profile associations, or other configuration metadata. An
  apply creates a private diagnostic backup and commits a new generation;
  dry-run remains non-mutating.

## 0.186.33 - Unreleased

- Align the product manifest with the workspace and remote package version so
  the formal native-package provenance guard can admit the release inputs.

## 0.186.31 - Unreleased

- Preserve the reviewed, attempt-local Git cache for Trunk's isolated offline
  Cargo metadata resolution during the sealed plugin package build.

## 0.186.30 - Unreleased

- Keep the manifest-bound copied Cargo cache immutable during the plugin-only
  release build by using a separate writable per-attempt cache. The validated
  package recipe is now published and hash-bound in the sealed provenance
  inputs required by the staged web preparer. This is a source-contract repair;
  it does not establish package, installation, activation, or deployment
  acceptance.

## 0.186.28 - Unreleased

- Parse the pinned Kanon component-candidate validator report as structured
  JSON. A top-level boolean success result, its expected stage, and an issues
  array are required before the source-only provenance stage can emit a
  candidate; formatted valid JSON is accepted while misleading or malformed
  reports fail closed before package work.

## 0.186.22 - Unreleased

- Require each hash-bound staged Cargo, Rustc, Trunk and WebAssembly helper to
  pass its declared `--version` probe under Bubblewrap network isolation before
  a closure accepts it. ABI or loader failures retain their diagnostic and fail
  before any Cargo or package work; this is source-only contract behavior.

## 0.186.21 - Unreleased

- Use stable Cargo tree resolution in the offline plugin-process preflight,
  keeping registry crates vendor-bound while requiring the staged exact Git
  checkouts. This source-only contract does not establish package,
  installation or deployment acceptance.

## 0.186.20 - Unreleased

- Stage, bind and use all four exact locked Git dependency checkouts in the
  offline plugin-process closure. The source-only runner now rejects missing,
  substituted or symlinked Git cache inputs before locked offline resolution;
  it does not establish package, installation or deployment acceptance.

## 0.186.19 - Unreleased

- Make ``dasobjectstore-remote upload --dry-run`` render its validated plan
  without invoking a configured credential helper, contacting S3, submitting a
  daemon job or transferring data. Paired grant and session validation remain
  fail-closed before rendering. This is source-only remote-client behavior; it
  does not qualify a package, deployment, Pistis session, Site Trust or S3
  runtime.

## 0.186.17 - Unreleased

- Reject `dasobjectstore-remote upload --daemon-socket` unless
  `--submit-to-daemon` is also selected. This prevents a custom socket from
  being silently ignored while the client takes the local AWS upload path;
  ordinary local uploads and explicit daemon submission remain unchanged.
  This is a source-only fail-closed CLI correction, not a daemon, package,
  installation, activation or runtime claim.

## 0.186.10 - Unreleased

- Make the F05 network-isolated package runner bind each external attempt at a
  stable internal path and set explicit payload modes. This removes
  attempt-directory leakage from native and Web/WASM build inputs while
  preserving the copied sealed closure, offline dependency policy, provenance
  and Bubblewrap network isolation.

## 0.185.10 - Unreleased

- Make Monas the fail-closed Web default: a DASObjectStore browser bundle with no explicit host marker now selects the federated Monas/Pistis flow rather than rendering a local username/password form. Monas-configured server routers use the host-composed API only, so local browser authentication and local session issuance remain unavailable. A direct appliance server without an injected verified host context cannot establish a human session.

## 0.185.9 - Unreleased

- Align the product manifest with the workspace and package version. This
  restores the fail-closed release-version guard used by the native DEB
  builders; it does not alter package activation, trust, installation or
  service lifecycle behaviour.

## 0.185.8 - Unreleased

- Correct the Debian package-asset validator to require the declared Linux
  target output used by the remote-DEB builder. This restores the reviewed
  `amd64` and `arm64` build path without changing package activation, trust,
  installation or service lifecycle behaviour.

## 0.185.7 - Unreleased

- Make the remote Debian builder bind its package architecture to a reviewed
  Linux Rust target. A formal `arm64` build now compiles
  `aarch64-unknown-linux-gnu` and packages that target output; `amd64` uses
  `x86_64-unknown-linux-gnu`. Builders on non-Linux development hosts must
  declare the selected Debian coordinate and fail before compiling if it is
  unsupported, rather than relabelling a host binary as deployable Linux code.
  The change does not authorize a release, installation, service activation,
  trust change, or remote login.

## 0.185.6 - Unreleased

- Advance the DASObjectStore and `dasobjectstore-remote` package version after
  the compatible 0.185.5 package-lifecycle repair. This allows the formal
  package builder to distinguish the changed service-restart assets from the
  retained 0.185.5 package source while preserving the existing exact lock,
  provenance, signature and host-activation boundaries.

## 0.185.5 - Unreleased

- Package an inert, product-owned DASObjectStore development-validation cohort
  for Base Camp 0.127.0. The selector, immutable source manifest, policy,
  task catalogue and reviewed CI recipe are installed only as data; package
  installation neither configures a webhook or credential nor starts Jenkins
  or a DAS service. The task binds the canonical 0.185.4 source revision and
  its exact Prosopikon, Proxenos and Thesaurophylax dependency closure, uses
  the mounted checkouts as credential-free Cargo mirrors, and runs the existing Rust checks only after a normal
  authenticated checkout boundary. This is source/package layout work, not a
  package release, Jenkins execution, dossier, signature, deployment or host
  activation claim.

## 0.185.4 - Unreleased

- Advance the DASObjectStore and `dasobjectstore-remote` source closure to
  canonical Proxenos 0.61.0. This repairs the release-train witness mismatch
  caused by the retired 0.58.0 public Site Trust source pin, while preserving
  the existing keyless remote client boundary and all credential, provenance,
  and host-activation gates.

## 0.185.3 - Unreleased

- Let the existing peer-authenticated Monas service inspect readiness of its
  exact `phoreus` and `ergasterion` profiles before their store registration
  exists. Preserve other administrator/store-read checks and every verified
  Pistis subject requirement for provisioning. No administrator group is added,
  no payload access is granted, and a missing binding is not readiness. This
  source correction requires the coordinated immutable dev6 Kanon successor.

## 0.185.2 - Unreleased

- Accept canonical Kanon v1alpha3 locksets in the remote package guard while
  retaining v1alpha2 compatibility and all exact source, version and projection
  authority checks. Unknown schemas still fail closed. This packaging-only
  correction is coordinated in Kanon #339 (comment 5592127672) and requires
  a new immutable Kanon successor before release;
  no historical lockset or formal acceptance gate is changed.

## 0.185.1 - Unreleased

- Require signed AWS upload payloads for explicit remote sessions using a
  process-private configuration, and in newly installed managed AWS profiles.
  Preserve credentials, CA verification, endpoint and proxy environment; pass
  the selected region explicitly. No shared user config is rewritten by upload.
  Include the reviewed mounted EasyConnect polling-route correction. Kanon #339
  3477d3a coordinates this successor; historical r7/0.177.4 remain unchanged.

## 0.185.0 - Unreleased

- Add existing-only, single-snapshot custody verification and bounded exact-byte
  acquisition via a concrete Unix FIFO-supervised Garage reader. Preserve old
  APIs and persisted formats; no endpoint, credential reopening or lifecycle
  authority is added. ADR 0010 and Kanon #339 f95174a coordinate source work.

## 0.184.0 - Unreleased

- Add a synchronous finite-inventory custody operation using the existing
  conditional writer/readback and sealed ledger, consuming each role handoff
  once per batch. Prevalidate the full selected inventory; preserve partial
  retained results and consumed authority on failure without retry or cleanup.
  Existing single-object behavior and persisted schemas remain unchanged.
  Share inventory validation with the planner while preserving its prefixed
  digest wire; reject aggregate-size overflow. ADR 0009, issue #205 and Kanon
  #339 (930e58f) coordinate this source-only capability. No reader continuation,
  lifecycle, credentials, host invocation or custody eligibility is supplied.

## 0.183.0 - 2026-09-08

- Extract the existing custody provisioning, admission and retention paths into
  an explicitly configured custody-only service controller. Existing daemon
  entry points delegate to it; namespace claims, sealed catalogues and one-use
  handoffs are unchanged. Programme #265 and Kanon #339 (c892a6d) coordinate
  this source-only composition. No lifecycle execution, credentials, package
  selection, immutable release record or custody review asset is changed.

## 0.182.1 - 2026-09-07

- Correct the legacy Phoreus producer-declaration regression test to assert
  that the current custody source line remains outside its historical range,
  rather than hard-code an older workspace version. The declaration and all
  runtime behavior remain unchanged. Align the root source product manifest
  with the workspace version. Source-only Kanon companion: #335;
  no package selection, compatibility qualification or host change is made.

## 0.182.0 - 2026-09-07

- Add a source-only, pure custody bootstrap input planner and purpose-fixed
  read-only CLI, with strict closed/duplicate-key decoding, raw input binding,
  role/path/target/retention conflict checks and redacted non-authoritative
  results. Programme #251 and Kanon #331 coordinate the source slice; no
  runtime, credential, package selection or immutable r239 change is made.

## 0.181.0 - 2026-09-06

- Package the reviewed local trusted-administrator custody Garage service,
  Compose, and systemd credential drop-in templates as non-secret, mode-0644
  documentation assets only under
  `/usr/share/doc/dasobjectstore/custody-review/`. DEB and RPM payloads do not
  install units or drop-ins, render configuration, create credentials, custody
  state, markers, catalogues, buckets, or ledgers, or enable, start, restart,
  or invoke a custody service or Docker Compose. The supported assurance label
  remains `local_trusted_administrator_overlay`; this release does not claim
  Garage Object Lock, WORM, provider-enforced retention, deployment, or a
  formal S4--S8 result.

## 0.180.0 - 2026-09-05

- Add a source-only local trusted-administrator custody-retention overlay for
  a fresh dedicated Garage bucket. It seals target-bound configuration and
  append-only content-addressed object/version/event/readback records, requires
  a distinct reader readback, permanent legal hold, and later-only retention
  extension. Normal mutable store layout, owner-capable provisioning, CLI
  fallback, profile binding, and registry paths cannot represent a custody
  profile and reject raw fields/retired bootstrap coordinates.
- Define a dedicated no-owner Garage provisioning plan with separate attended
  provisioner, writer, and reader identities, plus an off-NUC signed,
  expiring monotonic attestation consumer contract. The assurance label is
  explicitly `local_trusted_administrator_overlay`; it is not independently
  administered storage and does not alter r237/r7 Remote 0.177.4.
- Add the concrete daemon Garage custody boundary: a non-idempotent fresh
  bucket provisioner with no owner grant, conditional content-addressed S3
  PUT, distinct HEAD/GET readback, sealed fresh-bucket evidence, dedicated
  daemon admission, and one-use external formal-attestation consumption.
- Harden that source-only boundary with a separate custody Garage
  control/data-plane configuration, immutable store-and-bucket admission
  claims, canonical catalog-to-ledger binding, and a secret-free daemon retain
  request. Normal registry/layout routes fail closed on a sealed store or
  bucket alias; the only production one-use credential handoff is an attended
  systemd service credential, never persisted by DASObjectStore.
- Add the inactive-by-default systemd custody credential handoff and the
  reviewed-but-unpackaged isolated Garage Compose/service templates. Writer
  and reader material is read only from systemd's private credential directory
  using opaque references and atomically consumed with a hash-only marker;
  package installation never renders, loads, enables, or starts custody.
- Complete the source-only custody hardening: active custody composition has
  one canonical catalog binding injected into normal registry/layout/
  provisioning/reconciliation guards; path and endpoint aliases fail closed;
  the sealed local non-shortenable policy and hold authority are bound into
  ledger/receipt/readback evidence without claiming Garage Object Lock or
  provider WORM. Add the strict raw-JCS, pinned Ed25519 off-NUC journal that
  issues a nonce before read, consumes one terminal attempt, and performs
  atomic full-measurement formal-gate consumption. The previous v1 digest-hook
  formal consumer is disabled.
- Replace the custody-admission fresh-proof transport with a daemon-owned,
  one-use opaque provisioner handoff. The attended systemd credential boundary
  resolves the sealed plan in-process before the isolated Garage adapter is
  called; neither a raw Garage plan nor key material crosses the server API.
- Complete the source-only active-catalog repair: propagate the exact configured
  catalog into normal capacity, ingest, profile, creation, destructive, and
  startup-recovery routes; deny sealed StoreId and bucket aliases before any
  ordinary effect; require exact writer/reader opaque-reference binding; and
  make an enabled daemon atomically retain a canonical private activation
  marker before custody composition. Legacy CLI consults only that marker,
  denies active/malformed state before direct control, and otherwise preserves
  inactive legacy behaviour; a caller-selected daemon configuration is never
  authority. The same guard denies inactive or alternate daemon startup before
  normal-plane composition while an active marker exists. The marker has no
  CLI/package removal path and survives restart pending a separately authorised
  attended deactivation transaction.
  Production formal-gate authority is strict v2 raw-JCS Ed25519 only; the
  former v1 observation/checkpoint implementation is test-only. No NUC, DGX,
  Garage, package, or formal-gate activation is qualified by these tests.

## 0.179.1 - 2026-09-04

- Correct the source-only S6 custody substrate so that it never captures,
  parses, or treats a raw S2 sealed-plan member as an accepted signing-authority
  selection. Every raw S2 variant fails at the mandatory typed-stage boundary
  before any writer or reader port can be called. A future shared typed
  Terraform-v2 verifier/evidence boundary is required; this release does not
  create it or qualify any candidate, package, host, or S6 transaction.

## 0.179.0 - 2026-09-04

- Add a source-only, fail-closed S6 dossier-custody substrate. It strictly
  stream-verifies the deterministic ``MNS6DCRP`` corpus envelope, external
  pre-custody JCS subject, complete manifest inventory, authority record/PEM,
  and required custody binding. Operational preflight and retention always
  deny until published typed S0--S5 validators and Jenkins evidence exist.
- Bind the two distinct public authorities required by the S6 source contract:
  the Kleidophylax release-record authority and Expedition S3 attestation
  authority. Reject a self-selected key or conflated authorities before the
  structural boundary fails closed.
- The substrate accepts only the isolated ``dasobjectstore-0180-nuc-debian``
  DAS-only Debian/AMD64 corpus shape as an interoperability fixture. It does
  not alter or qualify the historical r237/r7 Remote train.
- This release contains no daemon endpoint, Pistis lookup, provider backend,
  store configuration, package, lock, signing, custody result, S6 transition,
  NUC/DGX action, or deployment path. A separately reviewed formal delivery
  remains required before any custody substrate can be used for a release.

## 0.178.0 - 2026-09-04

- Add ``dasobjectstore-r237-bootstrap-observer``, a fixed local-root Linux
  observer with no arguments, input inventory, apply path, daemon connection,
  remote transport, or mutable operation. It uses descriptor-safe local reads
  and bounded read-only disk/S.M.A.R.T. probes to bind available NUC evidence
  to the reviewed r237 tuple and emits a redacted self-excluding JCS report.
- The observer is deliberately deny-only: complete Garage bucket inventory and
  exact future physical-placement proof are unavailable under current
  authority contracts. Its report is explicitly not S4, custody acceptance,
  remote deployment, or service activation; it cannot advance a release or
  provision storage.
- Harden the root observer command boundary: only fixed executable paths for
  ``lsblk`` and ``smartctl`` with verified root-owned, non-writable directory
  ancestors and final executable are accepted; inherited environment is
  cleared, and missing or untrusted tools fail closed rather than using PATH.

## 0.177.4 - 2026-09-02

- Correct the formal remote package guard to consume the canonical Kanon
  lockset passed by Terraform successor builds. Its authoritative ``id`` and
  digests must still agree exactly with the Terraform-generated catalogue and
  sources lock before compilation.

## 0.177.3 - 2026-09-02

- Make the remote DEB and RPM entry points formal-release only. They now
  reject an unbumped source revision and require a matching, explicit
  Terraform successor lockset, product catalogue, and sources lock before
  compiling. Remote package provenance records the validated lock authority,
  package version, and exact source revision.
- Align the DASObjectStore product manifest with the workspace package
  version, and make the release version guard reject future manifest drift.

## 0.177.2 - 2026-09-02

- Pin the appliance and standalone Remote client to merged-main Proxenos
  0.58.0. This is the exact public Site Trust exporter capability required by
  the Domain Certificate 0.17.0 NUC package; no storage schema, object data,
  remote CLI syntax, or trust-record format changes.

## 0.177.1 - 2026-09-02

- Pin the appliance and standalone Remote client to Proxenos 0.57.0 from
  protected ``main``. This aligns the checked-in Cargo graph, package-builder
  preflight and Kanon dependency closure used by retained Site Root receipt
  completion; substituted, stale or split Proxenos/Thesaurophylax sources
  remain a hard build failure.
- Correct the published, non-qualifying Phoreus limited-profile readiness
  declaration so its compatible producer package range is the actual 0.177.1
  patch release rather than a stale 0.176.11 assertion.

## 0.177.0 - 2026-09-01

- Make ``dasobjectstore-remote trust provision HOST`` the normal one-command
  Site Trust bootstrap. The remote client now obtains a bounded public
  ``PXCE/v1`` envelope only through a root-owned, pinned-SSH provisioning
  source, computes its authenticated digest locally, verifies it before any
  appliance HTTPS request, and writes only its process-local record and CA
  bundle.
- Preserve the existing manually transported bundle as explicit
  ``--air-gap`` mode. Normal provisioning no longer accepts manually typed Site
  UUID, envelope path, or digest fields, and it never falls back to untrusted
  appliance HTTPS.
- Package the process-local Site Trust and pinned-source directories plus the
  shared authority/client provisioning contract in standalone remote DEB/RPM
  payloads. Missing source records, SSH host-key/authentication failures,
  unsupported authority export capability, malformed or substituted envelopes,
  foreign Site UUIDs, and HTTPS bootstrap attempts now fail with precise,
  non-secret diagnostics without changing trust state.
- Require source-record onboarding through an independently authenticated
  organisation package, configuration-management run, or read-only container
  mount. The remote client deliberately has no ``trust source import`` command:
  accepting a caller-supplied SSH pin or identity would weaken the bootstrap
  boundary it is intended to establish.

## 0.176.11 - 2026-09-01

- Pin the package and remote-client dependency closure to Proxenos 0.56.1
  from protected ``main`` and its exact Thesaurophylax 0.72.3 custody source.
  Every DEB/RPM builder now rejects a substituted, stale, split, or unlocked
  Proxenos/Thesaurophylax closure before compiling a payload.
- Update the compatible locked ``h2`` transport dependency to 0.4.16, which
  remedies RUSTSEC-2026-0258 before the appliance or remote client is built.

## 0.176.10 - 2026-09-01

- Publish the path-free, producer-owned DASObjectStore contract for Monas's
  limited Phoreus authenticated-entry readiness binding. It exposes neither a
  backend path nor a credential, and does not qualify a Phoreus package,
  runtime, full monolith, governed-work admission, or compute submission.
- Make the public v1 compatibility range executable so substituted, stale, and
  future-major binding declarations are rejected before a consumer can treat
  readiness as Phoreus evidence.

## 0.176.9 - 2026-08-31

- Restore autonomous durable settlement for SSD-bound artefacts stranded only
  by a historical HDD capacity exhaustion. The daemon requeues one eligible
  terminal job at a time without a user session, then applies ordinary
  capacity selection, checksum verification, and immediate SSD eviction.
  Checksum, path, policy, cancellation, and metadata failures remain
  fail-closed in review.

## 0.176.8 - 2026-08-31

- Preserve a package-managed QNAP DAS inventory in the Enclosures view when
  the kernel exposes no enclosure device and no live marker-backed mount roots
  are available. The UI labels this as a read-only managed-storage manifest
  fallback, marks unavailable members as unavailable rather than mounted, and
  disables preparation. It never adopts, mounts, migrates, normalizes,
  rebalances, deletes, or otherwise changes retained ObjectStore data.

## 0.176.7 - 2026-08-31

- Complete ``dasobjectstore-remote --no-browser`` pairing through the
  appliance's authenticated status-poll route. An approval browser on a
  separate host no longer receives or posts a DGX/container loopback callback.
  Its URL contains only a strong opaque server-issued handoff reference; the
  pairing, ObjectStore scope, transport, and expiry remain durable server state.

## 0.176.6 - 2026-08-31

- Make the full DASObjectStore DEB and RPM builders honour
  ``CARGO_TARGET_DIR``, matching the standalone remote-client builders. Formal
  external-target builds now package the binaries they actually compiled.

## 0.176.5 - 2026-08-31

- Allow bounded HDD balancing to run alongside durable SSD-to-HDD destage.
  Rebalancing continues to take maintenance action precedence, while foreground
  ingest and garbage collection preempt it. The housekeeping worker remains
  capped at ten percent of the configured available I/O capacity.

## 0.176.4 - 2026-08-31

- Make the standalone ``dasobjectstore-remote`` DEB and RPM builders honour
  ``CARGO_TARGET_DIR``. Formal builds can now isolate Cargo outputs outside
  the source checkout while packaging the binary that Cargo actually built.

## 0.176.3 - 2026-08-31

- Re-measure and fractionally rebalance each HDD destination immediately
  before durable destage. An ingest-time capacity reservation is atomically
  refreshed onto the currently most-free eligible disk or disks, and capacity
  is reported blocked only when no eligible destination can hold the complete
  artefact.

## 0.176.2 - 2026-08-31

- Require Terraform's standalone DEB/RPM staging route to prove and consume
  every direct internal Cargo source: Prosopikon, Pistis, Proxenos and
  Thesaurophylax. Package provenance now records all four immutable revisions;
  ambient Cargo caches cannot satisfy the signed Site Trust client build.

## 0.176.1 - 2026-08-31

- Delete each exact managed SSD payload in the same durable destage pass that
  has verified and promoted its required HDD copy or copies. A regression test
  proves that successful settlement records the eviction and leaves no staged
  payload behind; failures remain proof-backed residue for safe retry.

## 0.176.0 - 2026-08-31

- Canonicalize the Proxenos public Site Trust source URL in the remote-client
  dependency closure so the strict Kanon Cargo-lock verifier can bind the
  exact immutable source revision.

## 0.175.0 - 2026-08-31

- Add signed, process-local Monas Site Trust provisioning to
  ``dasobjectstore-remote``. The standalone DEB/RPM verifies Proxenos PXCE/v1
  before any HTTPS request and requires no remote Proxenos service or OS CA
  store mutation.
- Use provisioned Site Trust consistently for Monas EasyConnect login, retained
  control-session renewal, generated AWS CLI profiles, direct AWS CLI calls,
  and daemon-submitted S3 work.
- Carry the verified public CA-bundle path into AWS profile verification so S3
  traffic on compute hosts and read-only containers uses the same Site root.

## 0.174.0 - 2026-08-31

- Promote the existing idle storage-assurance work into the named
  ``disk_housekeeping`` daemon worker. It now safely evicts settled SSD
  residue even when HDD destage remains continuously queued, repeats
  evidence-based staging cleanup hourly, and writes a physical SSD-residency
  report that distinguishes settled residue, pending HDD work, orphaned data,
  provider-managed bytes, and unexplained payloads.
- Enforce a bounded maintenance I/O rate of at most ten percent of the
  configured available capacity, and rotate verified HDD placements after nine
  weeks when copy separation permits it (otherwise re-hash them fail-closed).
- Add signed, process-local Monas Site Trust provisioning to
  ``dasobjectstore-remote``. The standalone DEB/RPM verifies Proxenos PXCE/v1
  before any HTTPS request and requires no remote Proxenos service or OS CA
  store mutation.
- Use provisioned Site Trust consistently for Monas EasyConnect login, retained
  control-session renewal, and generated AWS CLI profiles.
- Carry the verified public CA-bundle path into AWS profile verification so S3
  traffic on compute hosts and read-only containers uses the same Site root.

## 0.173.32 - 2026-08-31

- Restored the protected DASObjectStore remote-connection approval action by
  deriving a valid CSP nonce from the host CSRF binding rather than placing the
  `sha256:` prefix in the nonce source.
- Aligned the remote approval screen with the Mnemosyne design language and
  made failures visible rather than leaving the approval control inert.

## 0.173.31 - 2026-08-30

- Repair historical ACL masks on retained SSD and HDD marker directories so
  the Monas authority can read the complete storage inventory.  The helper
  still grants only marker-scoped read/traverse access and never recurses into
  object payloads.

## 0.173.30 - 2026-08-30

- Treat marker-backed QNAP filesystem pools as supported managed enclosures
  even when the host exposes no kernel enclosure device.  The enclosure view
  now reports the detected pool instead of the misleading empty-state text.

## 0.173.29 - 2026-08-30

- Restore the Monas read-only managed-root projection for retained DAS disks.
  Package and storage-readiness gates grant the shared `mnemosyne-pistis-das`
  role traversal plus access to declared device markers only; payload data,
  credentials and private daemon state remain inaccessible.
- Mark retained registry entries as `Watch` whenever live metadata is absent
  or unreadable, instead of presenting historical/unavailable stores as
  healthy active services.
- Print the Monas approval URL even when the CLI launches a browser, making the
  QR-backed SSH workflow explicit and recoverable on a separate workstation.

## 0.173.27 - 2026-08-30

- Wire the daemon `health_summary` protocol to the authoritative persisted
  disk lifecycle state so integrated Monas readiness no longer reports a
  healthy, running DAS daemon as unavailable.
- Add fail-closed handling for missing metadata and regression coverage for
  compact and detailed health projections.

## 0.173.26 - 2026-08-30

- Normalize platform-specific `statvfs` capacity fields to the public `u64`
  storage contract so the GUI API builds consistently on macOS and Linux.

## 0.173.25 - 2026-08-28

- Publish the stable non-secret appliance identity through the existing
  ``mnemosyne-pistis-das`` package boundary. Upgrades repair retained identity
  metadata without replacing its bytes, first daemon startup publishes the
  create-once identity before consumers proceed, and package regressions reject
  unreadable, linked or substituted identity state.

## 0.173.24 - 2026-08-28

- Advance both Prosopikon dependencies to the merged 0.28.9 authority revision
  so DASObjectStore and Monas resolve one authority crate/type identity while
  retaining the fail-closed expired first-device recovery contract.

## 0.173.23 - 2026-08-28

- Pin Prosopikon 0.28.8 for one concrete Monas/DASObjectStore actor type
  identity while preserving the existing audience-bound actor contract. The
  package and local-container regressions reject split or stale Prosopikon
  revisions before a release can conceal an incompatible runtime boundary.
- Preserve the TUI bottleneck default with the Rust 1.93 derived form required
  by the strict release lint gate.
- Keep the authority-retirement V1 pass/fail contract unchanged while adopting
  the behavior-equivalent Rust 1.93 lint forms inside its implementation.
- Rename one private destage retry accessor to satisfy the Rust 1.93 convention
  lint without changing the command-line argument or request shape.

## 0.173.22 - 2026-08-24

- Mount the common DAS state root once in the protected authority-retirement
  service. Separate systemd writable bind mounts made the required source-to-
  archive rename fail with `EXDEV`; the package regression now requires the
  single mount namespace boundary used by the atomic transaction.

## 0.173.21 - 2026-08-24

- Resume the exact root-owned pre-archive retirement intent without requesting
  a second attended receipt. Recovery rebinds the durable intent to the locally
  reserved challenge, inactive legacy surface, unchanged authority bytes and
  fixed archive path before completing the atomic archive transaction.

## 0.173.20 - 2026-08-24

- Sample the DAS replacement-receipt verification clock only after the
  attended receipt request returns. A valid receipt issued after the
  operator's Face ID delay is no longer rejected as future-dated, and an
  orchestration regression fixes request, clock and verification ordering.

## 0.173.19 - 2026-08-24

- Restore the root-only `0600` metadata required by the formal authority
  projection finalizer after every DEB or RPM upgrade. Package scripts now
  reject symlink or non-file substitutions before repairing the retained
  projection input, preventing the general service-readable JSON policy from
  reopening this protected boundary.

## 0.173.18 - 2026-08-24

- Permit the root-owned authority-retirement parent to perform its single
  bounded `setuid`/`exec` transition to the unprivileged DAS receipt peer.
  Linux rejects that transition after `NoNewPrivileges` is set, which had
  prevented the helper from ever reaching the protected Monas socket.

## 0.173.17 - 2026-08-24

- Request the protected Monas replacement receipt through a bounded helper
  running as the kernel-authenticated `dasobjectstore` identity, while keeping
  receipt verification and the atomic root-owned legacy-authority archive in
  the root service parent. This closes the live peer-credential mismatch
  without accepting root on the protected Monas socket.

## 0.173.16 - 2026-08-23

- Accept the Prosopikon legacy-registry session shape with or without its
  optional UUID session identifier during formal authority retirement, while
  rejecting nil, malformed, duplicate, or otherwise extended records.

## 0.173.15 - 2026-08-23

- Treat systemd's persistent and runtime masked states as valid evidence that
  the retired standalone authority cannot activate, while continuing to reject
  every startable or indeterminate unit state.

## 0.173.14 - 2026-08-23

- Pin Prosopikon 0.27.4 so the formal DAS authority-retirement closure can
  project a quiescent checkpointed authority without SQLite attempting to
  recreate WAL coordination sidecars inside the private Monas directory.

## 0.173.13 - 2026-08-23

- Pin Prosopikon 0.27.3 so DAS Web/API authority consumers and package
  provenance use the same corrected Thesaurophylax purpose-four discovery
  contract as the formal Monas authority-retirement path.

## 0.173.12 - 2026-08-23

- Keep retained pre-Pistis EasyConnect v1 sessions readable for lifetime and
  revocation filtering without treating their absent formal identity fields
  as Pistis authority. Expired legacy sessions can no longer take the signed
  S3 service root offline, while formal identity operations still fail closed.
- Add regressions for the retained-session S3 outage and make the managed-disk
  eligibility assertion independent of live free-space measurement order.
- Keep the Linux Rust 1.93 strict lint release gate green with
  behavior-preserving default derivations and equivalent guard expressions.

## 0.173.7 - 2026-08-23

- Restore signed S3 ``ListBuckets`` at the gateway service root. A scoped
  EasyConnect credential sees only its bound ObjectStore bucket; unsigned,
  cross-route, and unrelated credentials remain fail-closed.

## 0.173.6 - 2026-08-23

- Keep Unix ``statvfs`` capacity arithmetic warning-free under the strict
  Linux release lint gate without changing its saturating byte calculation.

## 0.173.5 - 2026-08-23

- Restore exact semantic-version agreement between the DASObjectStore package
  and its public Mnemosyne product manifest, as enforced by the full Linux
  workspace release gate.

## 0.173.4 - 2026-08-23

- Isolate standalone-server CLI fixtures from an installed appliance's
  root-only production configuration, keeping the unprivileged Linux release
  gate hermetic without weakening production file custody.

## 0.173.3 - 2026-08-23

- Correct daemon capacity admission and Web/CLI capacity status for managed
  multi-HDD appliances. The unbound appliance profile now sums the strictly
  validated HDD mountpoints from ``managed-storage.v1.json`` instead of
  probing the unmounted parent directory on the system disk; malformed,
  missing, duplicate, or overflowing pool observations fail closed.

## 0.173.2 - 2026-08-22

- Extend the atomic Monas-integrated configuration migration to project the
  sealed Web/EasyConnect public origin together with the S3 endpoint, so a
  formally approved Site-origin move cannot leave DAS advertising its retired
  address.

## 0.173.1 - 2026-08-22

- Recover historical EasyConnect ingest-queue rows whose ``object_type`` was
  written as an ObjectStore retention class. Read-only CLI and Web activity
  inspection now applies the same canonical ``naive`` compatibility mapping
  as durable destage and object inspection, without rewriting live metadata.

## 0.173.0 - 2026-08-22

- Add Garage 2.3 native multi-HDD rendering with explicit per-directory
  capacities and read-only legacy paths. Compose and ``garage.toml`` data-dir
  rendering now share one validated directory contract, reject duplicate or
  read-only-only layouts, and retain the existing single-path behavior when
  the feature is not requested.
- Add ``service render-garage-data-config`` so operators can review the exact
  secret-free TOML storage stanza alongside the matching Compose mounts before
  changing a live provider. This does not launch Garage's active rebalance or
  remove legacy blocks.

## 0.172.1 - 2026-08-22

- Make ``dasobjectstore status`` report the configured HTTPS external-gateway
  descriptor and service instead of inferring a legacy Docker/HTTP endpoint.
  A configured private-IP Web or S3 origin is no longer reported remote-ready
  when that address is not assigned to the appliance.

## 0.172.0 - 2026-08-22

- Add an explicit product-profile provisioning entry point for a typed,
  credential-free Pistis host subject. The daemon request records the verified
  subject as its administrator and remains unusable through direct root,
  sudo, or unreviewed socket peers.

- Isolate the S3 reconciliation regression fixture from the installed host's
  live profile-binding registry, so the release gate exercises the intended
  Garage repair path on both build hosts and deployed appliances.
- Isolate the preverified enclosure-preparation contract fixture from a live
  appliance mount root, preserving its authorization-before-validation proof
  on an already prepared DAS host.
- Align the standalone-auth documentation gate with the Pistis-only human
  authority decision, retaining OS identities solely as daemon transport and
  ordinary writer-policy inputs rather than a local login fallback.
- Keep the TLS S3 probe fixture's pre-bound listener open when starting its
  server, eliminating an intermittent release-gate race on the reserved port.
- Synchronize the Mnemosyne product manifest with 0.171.12 and declare that
  standalone human authentication is host-owned by Monas/Pistis, not local to
  DASObjectStore.
- Flush and close generated report-renderer fixtures before making them
  executable, preventing intermittent Linux `ETXTBSY` failures under the full
  parallel workspace gate.
- Remove an avoidable unwrap from dynamic application-token scope validation,
  keeping the authority path clean under the warning-deny static gate.

## 0.171.11 - 2026-08-22

- Reconcile structurally verified direct-ingest capacity claims left by a
  stopped daemon before accepting new work. Durable destage and unfamiliar
  claims remain fail-closed, while abandoned reservations can no longer hide
  real free space from background storage normalization.
- Release direct-ingest disk claims when settlement, metadata publication, or
  the requesting connection fails, preventing the same leak during a running
  daemon process.

## 0.171.10 - 2026-08-22

- Escape the UDisks `$UID` placeholder as a literal in generated udev rules,
  keeping removable non-POSIX media policy valid with current systemd-udevd.
- Declare `smartmontools` as an appliance runtime dependency so health probes
  inspect real SMART data instead of reporting a missing-probe warning.

## 0.171.9 - 2026-08-22

- Prevent the Web and S3 gateway units from taking ownership of the daemon's
  shared Monas runtime and state directories. Starting either listener now
  preserves the `mnemosyne-pistis-das` group on `stores.json` and the daemon
  socket, so the fail-closed access boundary remains restartable.
- Align the local-container Prosopikon source check with the Kanon-resolved
  revision so the package-asset release gate validates the same source closure.

## 0.171.8 - 2026-08-21

- Align the direct `pistis-canonical` source pin with the Kanon-resolved
  Pistis relay correction so owner-built DEB/RPM artefacts cannot reject the
  verified Terraform closure.

## 0.171.7 - 2026-08-20

- Update the direct `pistis-canonical` dependency to the merged Pistis
  maintenance revision `51ba52d504eff3ebd67b9b7d6e948a3f9b84d958`, removing
  the retired duplicate source from the locked workspace dependency graph.

## 0.171.6 - 2026-08-20

- Update the direct Prosopikon integration pins to maintenance line merge
  `73bde0ecfc4bfa8e45e684a530085869e3d59db4` (Prosopikon 0.27.1).

## 0.171.5 - 2026-08-20

- Include the packaged Monas access-boundary helper in the RPM file manifest,
  keeping RPM and DEB payloads aligned for the native DAS service boundary.

## 0.171.4 - 2026-08-20

- Align the DEB/RPM package preflight with the pinned Pistis git dependency:
  release builds now reject stale local patch overrides instead of requiring
  a sibling checkout override that is incompatible with the reviewed source.

## 0.171.3 - 2026-08-20

- Permit the reviewed `mnemosyne-monas` peer to read readiness for the exact
  `phoreus` profile after Monas has authenticated the request through Pistis.
  The peer remains unable to read other stores or perform storage mutations
  through this read gate.

## 0.171.2 - 2026-08-19

- Add the explicit reviewed `mnemosyne-monas` host peer to the preverified
  Pistis profile-binding boundary. Monas must present the matching
  `mnemosyne-monas` subject identity over its service-owned Unix socket; the
  existing DAS GUI peer remains separately bound to its own service account.

## 0.171.1 - 2026-08-19

- Complete the PAM retirement boundary: packages, container/runtime images,
  acceptance fixtures, and operator documentation no longer install or expect
  a PAM authority. Monas/Synoptikon Pistis is now the default host authority,
  and legacy ``local_user`` configurations fail closed during validation.

## 0.171.0 - 2026-08-18

- Add the inactive daemon-owned Synoptikon projection prerequisite: the fixed
  local service peer can prepare an owner-derived, path-free intent, upload
  exact bounded bytes through the existing provider stream, settle only after
  live catalogue and verified HDD evidence, and read back only the terminal
  digest-bound object. The durable protected ledger makes prepare, settlement,
  and restart replay idempotent and reserves every authority sequence before
  readiness publication. No HTTP gateway, credential, unit activation, or
  Synoptikon route is enabled by this release.

## 0.170.0 - 2026-08-18

- Add the DAS-owned, path-free Synoptikon demonstration projection contract.
  It fixes the NUC producer, GB10 Oikodome consumer, and TLS endpoint identities;
  binds generation and source digest; requires daemon, catalogue, and port 3900
  readiness; accepts peer identity and mapping exclusions only in a canonical
  DAS-HMAC-authenticated opaque readiness proof; denies ambiguous mappings
  unless covered by exact owner evidence; and emits digest-bound, exact-replay
  HDD-settlement evidence. It does not activate a service or expose managed
  storage paths.

## 0.169.1 - 2026-08-13

- Restore the S3 gateway's provider-stream request constructors after the
  retained-dossier field addition, and compile the full workspace as a release
  gate so ordinary and multipart S3 ingress remain qualified.

## 0.169.0 - 2026-08-13

- Add the fixed-peer Expedition retained-dossier writer transaction. It
  validates the live Prosopikon/Pistis authority projection, commits bounded
  exact bytes through daemon-owned SSD ingress and configured HDD
  acknowledgement, constructs the canonical EvidenceRef, and independently
  reads the object back before returning a receipt.
- Pin Prosopikon 0.27.0 for the narrow retained-evidence grant projection.

## 0.168.8 - 2026-08-13

- Fail closed before opening the authoritative SQLite catalogue unless the
  configured SSD and every HDD are exact read-write mounts with the expected
  filesystem UUID, label, filesystem, and DAS role marker.
- Make the daemon, Web/API, S3 gateway, workspace broker, and retained Garage
  provider depend on one package-owned storage-readiness boundary.
- Remove Docker's autonomous Garage restart policy so an absent SSD cannot
  create a second node identity or metadata database on the system volume.
- Document and regress the resource-bound boot contract while retaining
  mergerfs only for isolated daemon-managed compute workspaces.
- Add a daemon-owned, store-scoped recovery action that dry-runs or atomically
  retries only terminal ``needs_review`` HDD-destage and scheduler rows.
- Accept the duplicate mount-table projection created by systemd service
  namespaces while still verifying the exact underlying device identity.
- Bound socket publication to the daemon's actual listening socket instead of
  racing service startup and terminating a healthy daemon prematurely.

## 0.168.4 - 2026-08-11

- Pin all Prosopikon integration surfaces to exact revision
  `526afc1f58cac208f31a91856306b606a6aedb9d` so DASObjectStore and Monas share
  the corrected 0.26.1 authority projection types without duplicate crate
  identities.

## 0.168.3 - 2026-08-11

- Align the signed local-authority retirement finalizer with the package-owned
  Monas configuration boundary by resolving the fixed `dasobjectstore` group
  and requiring `/opt/dasobjectstore/config.json` to remain exactly
  `root:dasobjectstore` mode `0640`.
- Add a regression that binds finalizer acceptance to the Debian package's
  enforced configuration ownership and mode.

## 0.168.2 - 2026-08-11

- Retry the exact durably reserved DAS challenge within one absolute
  300-second ceremony bound when the Monas connection or MDRR response is
  lost, allowing Monas to replay an already issued receipt without another
  Face ID ceremony. No retry changes or replaces the challenge.

## 0.168.1 - 2026-08-11

- Synchronize the locked local Pistis protocol package version with the exact
  clean `3bb6e96948734fbc6e7d6cf20b7805ff88011af2` checkout required and recorded
  by the release package dependency-provenance gate.

## 0.168.0 - 2026-08-11

- Correct the signed local-authority retirement boundary to resolve the fixed
  `dasobjectstore` service account and require the production registry's exact
  `dasobjectstore:dasobjectstore` ownership and `0640` mode. Root-owned `0600`
  projection, intent, archive and completion state remain unchanged.
- Add a no-input root finalizer that validates the fixed Prosopikon governance
  projection and protected producer provenance, independently observes the
  inactive legacy surface, and atomically publishes the sole accepted
  retirement projection with root-only metadata.
- Keep the fixed DAS request open for the bounded 300-second attended ceremony
  and validate/reuse the same durable challenge reservation after timeout or a
  lost response; a retry never generates or replaces the reserved challenge.

## 0.167.0 - 2026-08-11

- Package the no-argument, fixed-peer DAS replacement-receipt consumer and its
  manual one-shot systemd unit. The consumer durably reserves its challenge,
  accepts only a root-owned fixed verifier/probe projection, verifies Monas's
  canonical receipt, and invokes the atomic retirement boundary. The unit is
  shipped inactive until the accepted Site Trust discovery profile provisions
  the projection.
- Keep the local-container Prosopikon pin and package validation synchronized
  with the current immutable workspace dependency.

## 0.166.0 - 2026-08-11

- Add the package-owned fixed Monas replacement-receipt client. It sends only
  a non-zero one-use challenge through the bounded Unix frame, accepts only the
  exact fixed response and returns bytes exclusively to the full canonical
  receipt verifier. There is no endpoint override or local-authority fallback.

## 0.165.0 - 2026-08-11

- Add the package-owned DAS local-authority retirement boundary. It verifies
  the dedicated attached ES256 Monas receipt against a Site Trust-anchored
  root-only signer record, requires the closed legacy service/listener/route/
  helper/session inventory inactive, and preserves the exact registry through
  durable intent, same-filesystem atomic archive rename/fsync and completion
  manifest publication. Install/upgrade remains non-activating; rollback stays
  a separate unavailable recovery contract.

## 0.164.0 - 2026-08-11

- Package the producer half of the least-privilege Monas integration boundary.
  Only the authoritative store registry and live daemon socket are projected
  through `mnemosyne-pistis-das`; credentials, local-auth state, storage data,
  private TLS material and unrelated DAS state remain private. Service startup
  and upgrades now reject missing registries, unsafe metadata and stale sockets
  without restarting the storage data plane or retiring `auth/users.json`.
- Pin both Prosopikon crates to the merged 0.24.0 reconciliation authority at
  `60a77cf495bcf0018324ed56e39119702fb6e453`, keeping the embedded
  `AudienceBoundActorContext` type identical to the Monas consumer.

## 0.163.2 - 2026-08-11

- Validate canonical integrated-Monas login through the operating-system trust
  store and exact HTTPS IP or DNS identity. Integrated login no longer requires
  or records the obsolete per-endpoint appliance certificate pin; explicit
  ``legacy-standalone`` EasyConnect retains its enrolled-certificate boundary.

## 0.163.1 - 2026-08-11

- Route canonical remote login through the integrated Monas authority boundary
  on port 8443. Port 8448 is available only through the explicit
  ``legacy-standalone`` authority profile.

## 0.163.0 - 2026-08-11

- Add ``external_gateway`` S3 ingress mode for Monas-integrated deployments.
  The Web/API server publishes the complete dedicated-gateway descriptor to
  remote login without binding port 3900, preventing listener collisions while
  retaining the dedicated gateway and fail-closed Pistis authority boundary.
- Prove aggregate package lifecycle never auto-activates either the Web/API
  server or dedicated S3 gateway unit.
- Ship the Web/API package profile with Monas authority and reject legacy
  ``local_user`` authority whenever ``external_gateway`` is selected.
- Package an atomic migration command for preserved conffiles so operators can
  adopt the Monas-authoritative external-gateway profile without replacing TLS
  or unrelated runtime settings.

## 0.162.3 - 2026-08-11

- Restore the verified sibling source patches required by the release package
  provenance preflight. Package builds still require clean Prosopikon and
  Pistis checkouts at the exact revisions pinned by the workspace.

## 0.162.2 - 2026-08-11

- Make the release-version guard safe under ``set -o pipefail`` by parsing
  manifests and changelogs without early-closing pipelines. This preserves the
  uniqueness enforcement in the exact Debian package build environment.

## 0.162.1 - 2026-08-11

- Assign a unique patch release to the Prosopikon 0.23.0 installation-owner
  alignment and canonical remote-login aggregate. Package builds now reject a
  package-relevant source revision that reuses its first parent's version,
  preventing two different aggregate artifacts from sharing one Debian
  version.

## 0.162.0 - 2026-08-11

- Consume Prosopikon 0.23.0 from exact merge revision
  ``446c9a359eea1ffa2ca4f53b4dd2bdf950b610e2``. Embedded DASObjectStore now
  shares Monas's governed first-installation-owner actor type and accepts its
  explicit ``dasobjectstore/Administer`` entitlement without username,
  operating-system, local-account, or global-administrator translation.
- Add the canonical ``dasobjectstore-remote login HOST STORE --username USER
  --set-s3-config`` workflow. It creates a fresh browser-approved Pistis
  pairing, requires the approved actor and exact ObjectStore to match, commits
  only the scoped temporary session, and atomically installs and verifies the
  AWS profile without printing credentials. The retired local-password
  ``authenticate`` command remains a fail-closed rejection boundary rather
  than becoming a compatibility path around Pistis.

## 0.161.12 - 2026-08-11

- Advance the shared embedded identity boundary to Prosopikon 0.22.1 at
  immutable merge revision ``afe9fd3d52804f188cbf35c48fafa274a8903f0b``.
  Monas and DASObjectStore retain identical exported actor types while durable
  identical consumed-invitation history is canonicalized fail-closed.

## 0.161.11 - 2026-08-11

- Align both embedded identity dependencies with Prosopikon 0.22.0 at immutable
  merge revision ``f4ba81e893136525e961eb4bdb995e70ef6085fa``. DASObjectStore
  and Monas therefore consume the same exported Pistis actor types and typed
  production runtime identity boundary without a local compatibility adapter.

## 0.161.10 - 2026-08-11

- Align the embedded authority boundary with Prosopikon 0.21.0. DASObjectStore
  continues to accept only Monas-projected Pistis actors while sharing the
  generation-aware mobile device-replacement authority types required by
  Monas.

## 0.161.9 - 2026-08-10

- Align the embedded Prosopikon authority boundary with 0.20.0 so Monas and
  DASObjectStore consume one compatible actor-authority type.

## 0.161.8 - 2026-08-10

- Advance Prosopikon to immutable revision
  `81dd19cbd1bd67b768652d0a2e177a4a8c0e5987` (#52), preserving one actor type
  with Monas while adopting the governed expired bootstrap-invitation reissue
  transition. DAS authentication and data-plane behavior are unchanged.

## 0.161.7 - 2026-08-10

- Advance both Prosopikon workspace dependencies to immutable revision
  ``34458e6861847bdeaa82ab0351dd6b17c98193f4``. DASObjectStore and Monas now
  share the exact signer-security-identity and `AudienceBoundActorContext`
  types required by the provider-enrolment composition; storage behaviour and
  authority policy are unchanged.

## 0.161.6 - 2026-08-10

- Declare the full Debian appliance package as the provider and replacement
  for the former remote-client-only package. A formal appliance installation
  can now transition an existing ``dasobjectstore-remote`` client without an
  unpack collision, while preserving the same client binary and configuration.

## 0.161.5 - 2026-08-10

- Accept either the distribution Docker package or the supported Docker CE
  package as the Debian container-runtime dependency. This prevents APT from
  attempting to replace an already managed Docker CE installation while
  retaining the mandatory Buildx dependency and non-activating package
  lifecycle.

## 0.161.4 - 2026-08-10

- Advance both Prosopikon workspace dependencies to immutable revision
  ``940fc6bbb46f89737fe6a80fd78fe1eecd956f3e`` (Prosopikon #50) and record
  its exact Pistis revision. This keeps DASObjectStore and Monas on one
  `AudienceBoundActorContext` type identity while adopting the atomic unused
  custody-profile transition; DAS authority, routing, package lifecycle, and
  storage behaviour are unchanged.

## 0.161.3 - 2026-08-10

- Advance both Prosopikon workspace dependencies to immutable revision
  ``0a2f82b4938bdcfde61a33aeb89ba62bf3ab3ffa`` (Prosopikon #49). This is a
  dependency lockstep only: it adopts the shared typed Site Trust endpoint
  identity contract without changing DASObjectStore adapters, actor policy,
  authentication behaviour, package lifecycle, or host state. The version is
  deliberately above the already-installed 0.161.1 appliance package; package
  builders must never produce a formal downgrade.

## 0.160.2 - 2026-08-09

- Advance both Prosopikon workspace dependencies to immutable revision
  ``19ce07d763c131bae6d925c12f8368f464efd926`` (Prosopikon #45), retaining
  one shared authority type identity with Monas. This is a dependency lockstep
  only; DASObjectStore authority, authentication, package lifecycle, and host
  behaviour are unchanged.

## 0.160.1 - 2026-08-09

- Advance both Prosopikon workspace dependencies to immutable revision
  ``aa920e024fb3e33f28a367798ec0d2323a7caf17`` so DASObjectStore and Monas
  use one `prosopikon-core` type identity. This is a dependency lockstep only:
  it introduces no DAS authority adapter, authentication fallback, package
  lifecycle change, or host mutation.

## [0.160.0] - 2026-08-09

### Added

- Add the fixed-peer, verified-Pistis-scope daemon endpoint for an exact
  Jenkins dossier evidence read-back. It derives the canonical
  `jenkins.dossier` EvidenceRef only from a committed provider object, re-reads
  bounded bytes through the daemon, and fails closed on scope, size, or digest
  mismatch. It has no local-user, OS-role, session-cookie, capability, or
  fallback authority path.

## [0.159.1] - 2026-08-08

### Fixed

- Correct the Jenkins dossier EvidenceRef contract: ``subject_digest`` binds
  the versioned, domain-separated Jenkins dossier subject projection, not the
  final dossier digest that contains the EvidenceRef itself. The final
  canonical dossier digest remains reference-complete and approval-bound.

## [0.159.0] - 2026-08-08

### Added

- Add the owner-side canonical projection for a committed `jenkins.dossier`
  EvidenceRef. The projection binds an exact immutable DAS object version to
  the domain-separated Expedition dossier subject digest without carrying
  authority or secret material. Live Monas/Pistis grant admission, daemon
  persistence, independent read-back, and retained Jenkins qualification
  remain separate fail-closed gates.

## [0.158.1] - 2026-08-06

### Security

- Make Debian package installation and upgrade non-activating.  The
  maintainer scripts now install files and reconcile non-secret service state
  only; they never enable, start, restart, or stop DAS services.  Operators
  retain explicit control of every runtime transition.
- Extend the package-auth guard and regression suite to reject PAM and retired
  local-human-authority payloads as well as automatic service activation.

## [0.158.0] - 2026-08-06

### Security

- Remove standalone local-human authority from the packaged product. DAS now
  accepts human authority only from a verified Pistis/Monas host context; it
  no longer installs PAM policy, setuid helpers, local-auth migration tooling,
  browser login/session routes, or a locally rooted session store. Public
  Pistis discovery/pairing and signed machine-token exchange remain explicit,
  regression-tested boundaries.

## [0.157.48] - 2026-08-06

### Security

- Add the complete host-composed maintenance authority bridge for ObjectStore
  drain, delete, repair, deduplicate, and ingest-queue drain. Each operation
  requires a matching verified Pistis `storage_administrator`, forwards that
  subject only through the fixed packaged peer, and rejects direct root, sudo,
  and `dasobjectstore-admin` socket authority before non-dry maintenance.
- Add typed GUI maintenance DTOs, bounded-priority daemon client methods, and
  recording-route coverage for the complete five-operation set.

## [0.157.47] - 2026-08-06

### Security

- Require profile binding and profile migration mutations to arrive through the
  fixed DAS GUI/API service peer with a versioned verified Pistis subject.
  Direct CLI, root, sudo, and local administrative-group authority fail closed.

## [0.157.46] - 2026-08-06

### Security

- Retire direct disk lockdown, retirement, and force-retirement authority.
  These mutations now require a versioned, non-secret Pistis subject from the
  fixed DAS GUI/API service peer; direct CLI, root, sudo, and local
  ``dasobjectstore-admin`` authority fail closed. The audited subject records
  only opaque subject/session/correlation identifiers and no local OS identity
  or credential material.

## [0.157.45] - 2026-08-06

### Security

- Require application identity registration, public-key registration, and
  credential revocation to arrive through the fixed DAS host-service peer with
  a non-blank verified Pistis subject. Direct root, sudo,
  `dasobjectstore-admin`, and CLI management paths fail closed; the signed
  application access-token exchange remains the explicit machine path.

## [0.157.44] - 2026-08-06

### Security

- Retire direct root, sudo, and ``dasobjectstore-admin`` authority for
  non-dry endpoint-inventory changes. The daemon now requires the fixed
  packaged host service peer and a non-blank verified Pistis subject before
  recording endpoint integration state.

## [0.157.43] - 2026-08-06

### Security

- Retire direct root, sudo, and ``dasobjectstore-admin`` authority for
  non-dry ObjectStore creation and destructive enclosure preparation. Both
  operations now require the fixed packaged host service peer and a non-blank
  verified Pistis subject; direct local peers fail closed before provisioning
  or formatting work is dispatched.

## [0.157.42] - 2026-08-06

### Security

- Retire direct root, sudo, and ``dasobjectstore-admin`` authority for daemon
  ingest-control mutation. The daemon request now carries a verified host
  subject only from the fixed packaged host service peer; direct CLI and
  local-authority paths fail closed before the global ingest state changes.

## [0.157.41] - 2026-08-06

### Security

- Make the host-composed boundary explicit: the standalone local Users &
  Groups workspace and its OS group mutation routes are unreachable even when
  a verified Pistis context is present. Monas and Synoptikon navigation omit
  Local Access; human identity and role management remain owned by Pistis and
  Prosopikon. The same composition excludes standalone dashboard and
  remote-upload routes rather than allowing a host route to inherit a local
  authority path; separately reviewed Pistis dashboard routes remain explicit.

## [0.157.40] - 2026-08-06

### Security

- Add a deletion-acceptance reachability regression for the preverified host
  composition. It proves that retained local registration/login/session,
  remote-local authentication, and users/groups routes are not mounted, and
  that raw cookies, bearer/session headers, and claimed OS identities cannot
  reach dashboard, browser, or daemon-backed administrator operations without
  a host-inserted verified Pistis context. No legacy component or package
  payload is removed by this release.

## [0.157.39] - 2026-08-06

### Security

- Migrate the remaining host-composed read-only dashboard family (Home
  telemetry, cached status, and ObjectStore capacity) to the verified Pistis
  viewer boundary. These routes carry no local session, password, PAM, POSIX
  user/group, or sudo-derived identity; capacity remains daemon-bridged and
  fails closed when its packaged peer is unavailable.

## [0.157.38] - 2026-08-06

### Security

- Add a host-composed provider-stream read route that requires a matching
  verified Pistis viewer plus a session-bound ObjectStore/canonical-prefix
  scope. The provider-stream daemon request carries the fixed-peer
  `ObjectBrowserVerifiedSubject` and rejects any coexistence with delegated
  OS authority or an application capability. The standalone S3 token path is
  unchanged.

## [0.157.37] - 2026-08-06

### Security

- Retire direct root, sudo, and ``dasobjectstore-admin`` authority for daemon
  ObjectStore ingest and acknowledgement policy updates. These mutations now
  accept only the fixed packaged host service peer with a non-blank verified
  host subject; direct CLI/socket calls fail closed before policy mutation or
  job recording.

## [0.157.36] - 2026-08-06

### Security

- Migrate the host-composed ObjectStores dashboard to the verified Pistis
  boundary. Visibility requires a matching `storage_viewer` role and the
  create-store affordance requires only `storage_administrator`; the route
  does not consult a local session, password, PAM, POSIX user/group, or sudo
  identity. A Pistis dashboard role deliberately does not imply legacy
  writer-group membership.

## [0.157.35] - 2026-08-06

### Security

- Add host-composed multipart part, status, and completion routes that require
  a matching verified Pistis `storage_operator` plus an in-process scope bound
  to the same subject, session, correlation, ObjectStore, and canonical object
  prefix. Missing, substituted, or widened scopes fail before daemon work;
  these host routes emit no delegated OS actor or provider credential.

## [0.157.34] - 2026-08-06

### Security

- Migrate the host-composed ObjectStore folder/archive download route to the
  verified Pistis browser envelope. The daemon accepts it only from the fixed
  `dasobjectstore` Unix service peer and revalidates its exact endpoint and
  canonical folder scope before resolving archive entries. This host route has
  no delegated-OS or provider-stream fallback.

## [0.157.33] - 2026-08-06

### Security

- Migrate the host-composed ObjectStore object-download route to the verified
  Pistis browser envelope. The daemon now accepts that envelope only from the
  fixed `dasobjectstore` Unix service peer and revalidates its exact endpoint
  and canonical object scope before serving data. This host route has no
  delegated-OS or provider-stream fallback.

## [0.157.32] - 2026-08-06

### Security

- Remove root as an accepted source of legacy delegated browser/workspace
  authority at the daemon Unix-socket boundary. The retained legacy
  delegation envelope is accepted only from the fixed packaged
  ``dasobjectstore`` Web/API service peer; direct root, sudo, and
  ``dasobjectstore-admin`` CLI/socket peers cannot manufacture a human actor
  through it. This is a bounded fail-closed cutover slice, not a replacement
  for the reviewed verified-Pistis daemon bridge.

## [0.157.31] - 2026-08-06

### Security

- Migrate the host-composed ObjectStore browser listing to the verified Pistis
  boundary. A matching `storage_viewer` and exact store scope now produce the
  peer-bound, canonical-prefix daemon subject; the route emits neither a
  local user nor a delegated POSIX authority.

## [0.157.30] - 2026-08-06

### Security

- Define the versioned `ObjectBrowserVerifiedSubject` GUI-to-daemon envelope:
  a fixed GUI peer identity plus verified Pistis subject, session,
  correlation, ObjectStore, and canonical-prefix scope. The contract rejects
  out-of-scope paths and coexistence with the legacy delegated POSIX actor.
  This release supplies only the typed contract and host-side mapping; route
  migration and daemon transport-peer enforcement remain explicit follow-on
  work.

## [0.157.29] - 2026-08-06

### Fixed

- Resolve the verified-Pistis Enclosures dashboard rebase without duplicating
  its host route. The host-composed endpoint remains available only through
  the matching verified Pistis viewer/administrator role boundary.

## [0.157.28] - 2026-08-06

### Security

- Add host-composed profile inspection routes that require both a matching
  verified Pistis `storage_viewer` role and an exact ObjectStore scope bound
  to the same verified session. Missing, substituted, and out-of-scope
  extensions fail closed before any daemon work; local sessions, passwords,
  PAM, POSIX groups, and sudo policy do not participate.

- Migrate the host-composed Enclosures dashboard to the verified Pistis
  boundary. Dashboard visibility requires a matching verified
  `storage_viewer` role and the administrator affordance requires only the
  closed `storage_administrator` role; this route does not consult a local
  session, password, PAM, POSIX user/group, or sudo-derived identity.

## [0.157.27] - 2026-08-06

### Security

- Migrate host-composed profile-object upload to the verified Pistis boundary.
  The daemon-owned write accepts only a matching verified `storage_operator`;
  it does not consult a local session, password, PAM, POSIX group, or
  sudo-derived identity.

## [0.157.26] - 2026-08-06

### Security

- Migrate host-composed profile-object deletion to the verified Pistis
  boundary. The daemon-owned deletion accepts only a matching verified
  `storage_operator`; it does not consult a local session, password, PAM,
  POSIX group, or sudo-derived identity.

## [0.157.25] - 2026-08-06

### Security

- Migrate host-composed portable profile-catalogue import to the verified
  Pistis administrator boundary and bounded priority daemon bridge. The route
  has no local session, password, PAM, OS-user, group, or sudo fallback.

## [0.157.23] - 2026-08-06

### Security

- Migrate host-composed enclosure preparation to the verified Pistis boundary.
  The destructive operation preserves its explicit format/data-loss
  acknowledgements, requires a matching verified `storage_administrator`,
  records that subject for the daemon, and uses only the bounded priority
  bridge.

## [0.157.22] - 2026-08-05

### Security

- Migrate host-composed ObjectStore creation to the verified Pistis boundary.
  Creation retains its explicit validation and confirmation marker, requires a
  matching verified `storage_administrator`, records that subject for the
  daemon, and uses only the bounded priority bridge.

## [0.157.21] - 2026-08-05

### Security

- Migrate host-composed administrator job status and cancellation to the
  verified Pistis boundary. Both operations require a matching verified
  subject and closed `storage_administrator` role and use only the bounded
  priority daemon bridge.

## [0.157.20] - 2026-08-05

### Security

- Migrate host-composed endpoint-inventory upsert to the verified Pistis
  boundary. The operation requires a matching verified subject and the closed
  `storage_administrator` role, records that subject for the daemon, and uses
  only the bounded priority bridge.

## [0.157.19] - 2026-08-05

### Security

- Migrate host-composed registered endpoint testing to the verified Pistis
  boundary. The operation requires a matching verified subject and the closed
  `storage_administrator` role, and reaches the daemon only through the
  bounded priority bridge.

## [0.157.18] - 2026-08-05

### Security

- Migrate the host-composed ObjectStore ingest-policy mutation to the verified
  Pistis boundary. The route requires a matching verified subject and the
  closed `storage_administrator` role, records that subject for the daemon,
  and uses only the bounded priority daemon bridge.

## [0.157.17] - 2026-08-05

### Security

- Remove the unreachable remote password-bootstrap implementation and its
  terminal password dependency. Historical authenticate/resync/recovery
  callers now stop at one fail-closed rejection before network, terminal, or
  configuration side effects. Remote access must use Pistis EasyConnect or a
  site-issued passwordless credential helper.

## [0.157.16] - 2026-08-05

### Security

- Retire the remote client's appliance-local password exchange and password
  forwarding. Legacy ``local-password`` selections deserialize only so they
  can be rejected with remediation; they cannot prompt, invoke a credential
  helper, or issue an authentication request. Remote access must use the
  browser-approved Pistis EasyConnect ceremony or a site-issued passwordless
  credential helper.

## [0.157.15] - 2026-08-05

### Security

- Add the first host-composed operational mutation: Pistis-preverified DAS
  administrators can control ingest only through the bounded priority daemon
  bridge. The route accepts no local credential, PAM result, password, POSIX
  user/group, or sudo-derived authority.
- Retire the remote S3 upload planner's `local-password` authority and
  `--username` input. The CLI now accepts only the site-authority path and
  rejects obsolete local-password selections without a fallback.

## [0.157.14] - 2026-08-05

### Fixed

- Provide a separable verified host-Web router so an embedding product can
  mount the DAS Web surface explicitly while retaining the same preverified
  actor boundary as the DAS API.

## [0.157.13] - 2026-08-05

### Fixed

- Restore supported host-route composition. Root-level router nesting is not
  supported by Axum and must fail closed rather than become a product routing
  dependency; Monas owns the product-root route correction.

## [0.157.12] - 2026-08-05

### Fixed

- Preserve a host-provided DAS Web root through nested product composition.
  The route remains inside the same preverified actor middleware; this changes
  no session, credential, local-authentication or data-plane behaviour.

## [0.157.11] - 2026-08-05

### Security

- Replace the preverified product router's broad dashboard composition with a
  deliberately host-composed status and planning API. It has no local
  authentication store and excludes routes that still depend on standalone
  local identity or password state.

## [0.157.10] - 2026-08-05

### Added

- Ship the dedicated port-3900 S3 gateway binary, hardened systemd unit and
  explicit TLS configuration in Debian and RPM payloads. The unit has no
  install target and package scripts cannot activate it; handover remains
  manual and fails closed if the old listener still owns the port.

## [0.157.9] - 2026-08-05

### Security

- Require the verified DAS role policy, rather than a route actor's copied
  role list, before Pistis EasyConnect can resolve an operating grant.

## [0.157.8] - 2026-08-05

### Security

- Establish package lifecycle coverage that rejects automatic activation of
  the dedicated S3 gateway. Its future handover remains operator-gated and
  manual; an installation or upgrade must not start, restart, or enable it.

## [0.157.7] - 2026-08-05

### Security

- Add the fail-closed DAS role-policy adapter. It derives the closed storage
  viewer/operator/administrator hierarchy only from an already verified
  Monas/Synoptikon host context; POSIX users, groups, sudo, headers, cookies,
  passwords and local authentication stores grant no role.

## [0.157.6] - 2026-08-05

### Added

- Add `dasobjectstore-s3-gateway`, a fail-closed dedicated TLS entrypoint for
  the existing authenticated SigV4 data plane on port 3900. It accepts only an
  explicit configuration and has no browser, user, password, or credential
  issuance surface.

### Security

- Separate the future S3 service handover from retirement of the legacy Web
  listener: the data plane remains available while Monas becomes the sole
  Pistis-verified product UI authority.

## [0.157.5] - 2026-08-05

### Security

- Expose the DASObjectStore status and dashboard API through the preverified
  Monas/Synoptikon host router only. These routes now require a verified host
  actor and do not receive the legacy appliance-local authentication store.

### Changed

- Keep legacy local-authenticated operational routes out of the preverified
  composition pending their role-policy migration; they are not a valid
  Pistis/Monas authority path.

All notable DASObjectStore release changes are recorded here.

This project follows semantic versioning. Patch and minor version bumps may be
made automatically for compatible work; major version bumps require explicit
agreement before landing.

## Unreleased

- Release 0.157.4 with a packaging-only systemd compatibility correction.
  Remove the obsolete `CPUAccounting=` directive from both daemon service
  units; contemporary systemd ignores it and emits a warning. Memory and I/O
  accounting, service identity, paths, storage policy, authentication, and
  runtime behaviour are unchanged. This source change does not install a
  package, restart a service, or alter mounted data.

- Release 0.157.3 adds a pure, fail-closed retained-Jenkins-dossier DAS
  prerequisite verifier. It binds one immutable Jenkins revision, exact
  `EvidenceRefV1`, byte count, and SHA-256 read-back comparison without a
  storage resolver, session/capability authority, receipt, promotion, or
  mutation path.

- Release 0.157.2 adds Proposed ADR-0006. It documents the review-only
  resolution for Reqwest's unavoidable transitive Rustls TLS 1.2 code while
  preserving AWS-LC-only/provider-neutral dependencies and requiring explicit
  TLS 1.3-only configuration and qualification. It changes no implementation,
  package, deployment, installation, activation or release claim.

- Release 0.157.1 with deterministic, external non-secret DEB/RPM package
  provenance sidecars and source-epoch normalization. This is a source-only
  packaging boundary: no signing, publication, installation, activation, or
  readiness claim is made.

- Add a synthetic, non-production, externally-verifiable Monas scoped
  read-back seam. It verifies only an already-issued capability through an
  injected verifier, then checks exact DAS object digest and size before
  emitting redacted seven-day synthetic observation evidence. It cannot issue
  authority, evaluate Site Trust, resolve or write storage, persist a receipt,
  or expose a credential, URL, key, or managed path.

- Add a credential-free, read-only Monas/Oikodome artifact prerequisite
  contract. It strictly compares an already decoded `EvidenceRefV1` against a
  pinned non-secret identity and fails closed on schema, digest, or identity
  mismatch. It does not resolve an object, establish trust, issue a
  credential/capability, mutate storage, or advance a workflow.

- Extract the accepted ADR-0004 reference decoder into the independently
  packageable ``dasobjectstore-reference`` library. Its source package contains
  only the non-secret decoder, positive vectors, and an offline downstream
  consumer fixture; it is not published and has no issuance, resolution,
  transport, storage, credential, capability, or authority behaviour.

- Add the first owner-side, in-process ``ObjectRefV1`` / ``EvidenceRefV1``
  decoder and canonical domain-digest verifier from accepted ADR-0004. It
  rejects duplicate decoded JSON names (including escaped spellings), arrays,
  non-canonical numeric tokens, unknown members, unsupported schemas, invalid
  scope/identifier/digest values, and digest substitution before any future
  authority or catalogue seam. This additive core contract has no transport,
  object issuance, resolution, storage mutation, credential, capability, or
  release-readiness behaviour.

- Repin the shared Prosopikon authority crates to permanent revision
  ``c4055d07c3d8715cd01d13775d1a51d529be64e7`` and advance the workspace to
  compatible 0.153.1. This consumes Prosopikon's one-source Pistis 6d52
  closure without altering storage, authority, protocol, schema, or
  authentication behaviour.

- Added a credential-free, read-only standalone appliance readiness preflight.
  It fails closed when the formal package, local-user authority, daemon/Web
  services, TLS private-key permissions, daemon socket, managed storage layout, or
  configured ObjectStore registry is absent or unsafe. It pins the documented
  standalone TLS paths and rejects blank ObjectStore identifiers. It creates no runtime
  object, credential, token, session, TLS asset, or service state and remains a
  non-production readiness gate rather than physical acceptance evidence.

- Align the authority-facing adapters with Prosopikon schema v11 so Monas,
  DASObjectStore, and Pistis share one product-audience-aware authority type.
- Restore the browser release build by selecting the reviewed JavaScript
  entropy backend for transitive ``getrandom`` 0.3 use on wasm32 only.
- Reconcile ADR-0005's reviewed cross-project revisions with the permanent
  Oikodome #69/#70 merge commits. The ObjectRef/EvidenceRef contract remains
  Proposed; this documentation update does not promote a storage authority,
  transport, schema, or runtime dependency.

- Reconcile ADR-0005 with Oikodome 1.0.0's merged legacy-runtime quarantine
  and Kanon #20's merged draft lifecycle contract.  The retained Oikodome DAS
  types are non-authorising, in-process validation seams; neither merge adds a
  DAS transport, object resolution, storage authority, package acceptance, or
  release evidence.
### Changed

- Align the Prosopikon authority pin with QR-bound Pistis host trust v4 so
  DASObjectStore and Monas use one exact authority type during the documented
  Kanon pre-lockset compatibility window.
- Pin the merged Prosopikon bare-earth authority transaction revision so Monas
  and DASObjectStore share one reachable Rust authority type and schema-v8
  provider contract after review branches are deleted.

- Align the Mnemosyne product manifest with the workspace's 0.153.0 capability
  version so product discovery cannot advertise the preceding release.
- Add a dedicated password-free ``dasobjectstore-remote trust enroll`` workflow
  that requires an explicit CA certificate or independently verified leaf
  fingerprint before the first EasyConnect pairing.
- Add an isolated, static evaluation service and configuration for a parallel
  TLS S3 listener, plus the fresh-authority Pistis grant procedure.
- Advance the exact Prosopikon pin to the bare-earth authority candidate whose
  atomic enrolment transaction makes the committed device immediately
  resolvable by Monas.
- Keep the reviewed local-container sibling substitution on that same exact
  Prosopikon revision so packaging qualification continues to fail closed.
- Fail the local Docker build when its reviewed Prosopikon sibling-source
  substitution drifts from the workspace dependency instead of silently
  falling back to a private Git fetch.
- Keep the opt-in development self-signing fixture compatible with the
  governed-identity schema while explicitly refusing any dynamic authority
  binding.
- Keep parallel daemon transport tests isolated even when the operating-system
  clock returns the same timestamp to concurrent socket fixtures.
- Add an atomic, revision-checked Pistis grant policy store and supported
  ``pistis-grant inspect/grant/revoke`` administrator workflow that resolves an
  email to exactly one active Prosopikon principal, persists immutable IDs, and
  validates the exact current S3-exported ObjectStore.
- Accept the credential-free Pistis EasyConnect approval contract, including
  exact authority/principal/session/grant/audit binding, explicit separation
  from OS identity, server-owned ceremony limits, idempotent durable exchange,
  and callback-to-polling recovery requirements.
- Correct standalone EasyConnect URL publication so daemon routes that already
  include the DASObjectStore product mount are not prefixed a second time.
- Render a bounded standalone login handoff for first-use EasyConnect browser
  approval, preserving header-based browser sessions without cookies or an
  authentication bypass and escaping hostile query content.
- Terminate direct S3 ingress with the appliance's native Rustls listener,
  reject plaintext or port-substituted public descriptors, and document
  explicit certificate trust, deployment evidence, and recoverable rollback.
- Verify the advertised direct S3 endpoint over native Rustls with the
  appliance's exact configured leaf and fullchain trust, bounded responses,
  and no redirects before protected approval and public exchange transitions.

- Add the Monas/Pistis EasyConnect HTTP boundary: loopback-only public pairing
  creation, host-session and CSRF-protected approval, one-time public exchange,
  and a browser approval page that posts the exchange capability directly to
  the loopback client without placing it in a URL.
- Preserve the immutable Prosopikon principal separately from the verified
  appliance-local policy username, re-evaluate current ObjectStore access at
  approval time, and reject requested-ObjectStore substitution in the durable
  pairing state machine.
- Complete the remote CLI's pinned-HTTPS create, form-POST callback, one-time
  exchange, and atomic config-generation installation using the server-owned
  S3 connection descriptor and asserted approval identity.
- Bound the daemon's live EasyConnect pairing repository, reclaim terminal and
  expired records during admission, and protect its Unix directory and
  secret-bearing file with owner-only permissions.

## 0.152.4 - 2026-07-29

### Fixed

- Settle zero-byte objects through native ingest by reserving a one-byte
  accounting floor per required HDD copy while preserving the object's true
  zero-byte catalogue size and checksum.

## 0.152.3 - 2026-07-28

### Changed

- Align the Monas product boundary on the merged Prosopikon 0.15 authority and
  executable conformance revision, preventing duplicate incompatible session
  authority types when Monas enables its production Pistis route.

## 0.152.2 - 2026-07-28

### Fixed

- Generate EasyConnect pairing, exchange, renewal, and revocation URLs from the
  configured public control-plane base URL so clean remote clients never
  receive appliance-local loopback action URLs.

## 0.152.1 - 2026-07-28

- Make the authenticated remote descriptor authoritative for the externally
  reachable S3 scheme, host, port, TLS requirements, bucket, region,
  addressing style, expiry, and supported operations.
- Reject direct-gateway HTTPS advertisements because the current listener is
  plaintext HTTP, and independently probe the advertised origin for a valid S3
  response before issuing credentials.
- Verify signed ListObjectsV2 and HeadObject using private provisional AWS
  files before publishing a profile; retain sanitized AWS diagnostics and
  rollback trust, session bindings, and AWS state coherently on failure.

## 0.152.0 - 2026-07-28

- Add ``dasobjectstore-remote resync`` as one integrated, idempotent workflow
  for appliance discovery, protocol negotiation, trust and session repair, S3
  profile installation/verification, and final ObjectStore readiness.
- Publish a backward-compatible versioned appliance descriptor with explicit
  protocol range, API schemas, capabilities, and server/daemon/gateway build
  identities instead of inferring compatibility from semantic versions.
- Add secret-free dry-run reports, explicit verified-replacement acceptance,
  rollback-safe provisional trust, and bounded ListObjectsV2 plus HeadObject
  verification for configured S3 profiles.

## 0.151.1 - 2026-07-28

- Reconcile authoritative remote sessions by ObjectStore across replaced
  appliance identities, select the binding matching enrolled endpoint trust,
  retire obsolete bindings in an archived generation, and rebuild exactly one
  S3 profile association without exposing credentials.
- Make config doctor, dry-run repair, applied repair, strict session lookup,
  and authentication use the same per-store uniqueness invariant.
- Continue the original authentication transaction automatically after safe
  identity-replacement repair instead of requiring a second invocation.

## 0.151.0 - 2026-07-28

- Separate the stable daemon-owned appliance identity from replaceable HTTPS
  certificates and preserve it across package reinstall, service restart and
  certificate renewal.
- Validate enrolled domain-cert certificate chains, server EKU, validity and
  DNS/IP SAN before automatically rotating a renewed leaf/SPKI binding, then
  require the authenticated API to prove appliance-identity continuity.
- Add the single-command ``dasobjectstore-remote trust repair`` recovery
  workflow and appliance-local ``dasobjectstore trust identity --json``
  evidence, with atomic rollback, real certificate details and fail-closed
  handling of replacement, wrong-CA, wrong-SAN and invalid certificates.
- Retire obsolete endpoint-alias session generations after authentication and
  bind the surviving session to the exact committed trust generation.

## 0.150.0 - 2026-07-28

- Make direct-S3 multipart completion survive gateway transport loss and
  daemon/gateway restart through reconnecting polls, deterministic durable
  jobs, restart recovery, queryable completion receipts, and safe structured
  recovery diagnostics.
- Correct ``ListMultipartUploads`` prefix and marker semantics, bounded
  pagination, effective response fields, and deterministic ordering.
- Add a guarded CODEX-only multi-GiB acceptance harness that interrupts
  completion, restarts both services, retries without retransmitting parts,
  verifies exact bytes, and checks for duplicate or leaked multipart state.

## 0.149.0 - 2026-07-28

- Make idle storage assurance restart-safe with a deterministic, private
  operation journal, independent recovery evidence, idempotent capacity-claim
  release, cancellation-aware hashing/copying, feasible multi-disk balancing,
  and atomic empty-disk drain completion.
- Add the typed ``dasobjectstore.staging_inventory.v1`` retained-byte contract,
  periodic daemon inventory, explicit coverage/accounting invariants, and an
  end-to-end Live Status ``Staging & attention`` presentation.
- Add a fail-closed, commit-bound EPIC C appliance harness for CODEX-only
  control-plane saturation, telemetry mapping, cancellation, PSI/device queue,
  and staging-recovery acceptance.

## 0.148.2 - 2026-07-27

- Gate the appliance-wide logical identity backfill on committed migration
  evidence so daemon restart does not replay multiple full-catalogue
  inspections before opening its control socket.

## 0.148.1 - 2026-07-27

- Redact daemon transport and join details from governed application HTTPS
  failures while preserving the safe typed status and ``no-store`` response
  policy.

## 0.148.0 - 2026-07-27

- Promote the strict Ergasterion governed binding-v2 capability exchange with
  RFC 8785-compatible Ed25519 proof verification, an independently admitted
  current host/Prosopikon authority, durable request/nonce replay protection,
  digest-only opaque capability custody, and atomic final-window renewal.
- Revalidate application, key, binding digest, tenant, host project revision,
  Prosopikon revision, revocation, scope, and byte budgets before every
  application-authorised catalogue, verification-status, or verified byte
  stream operation.
- Add non-secret readiness discovery, bounded no-store HTTPS routes, a
  root-admin trusted-binding admission command, and path-free application
  object snapshot, group-status, and read APIs.

## 0.147.0 - 2026-07-27

- Persist strict ObjectStore-creation intents before mutation, derive
  administrator authority from the local peer, reuse deterministic job
  identities for exact retries, reject changed replays, resume non-terminal
  phases, checkpoint capacity initialization before its side effect, and roll
  back intent-owned orphan capacity when definition publication fails.
- Add canonical logical object-version and placement identity across native
  SSD/HDD and portable/provider catalogue commits, with a non-destructive
  dry-run/apply legacy backfill that retains ambiguous evidence for review and
  runs idempotently at daemon startup.
- Add a persistent weighted lifecycle scheduler with per-class bounds,
  ObjectStore fairness, leases, retry, cancellation, restart recovery, and
  compatibility backfill for durable HDD-destage queue rows. Atomic byte-cap
  claims, independently renewed copy leases, and transactional
  pause/resume/retry keep the queue and scheduler from diverging.
- Preserve direct-to-HDD force replacement as a new immutable logical version,
  withdraw superseded native/provider placement evidence without deleting
  logical history, and fail closed on changed store or migration identity.
- Inspect logical-identity convergence before applying it at startup and retain
  a private, content-bound SQLite backup until the exact migration ``13`` name
  and ``0.13`` format marker are durably recorded.
- Preserve ``AfterHddPlacement`` as the ``generated_data`` default. Native
  ingest, reconciliation adoption, workspace promotion, and direct S3 now use
  one SSD-publication transaction that must hold a durable physical-capacity
  claim for every required HDD copy before ``AfterSsdIngest``
  acknowledgement; the unreserved helper is test-only.

## 0.146.4 - 2026-07-27

- Publish every non-dry-run generic ObjectStore creation to the daemon's live
  catalogue before accepting it. Fresh managed stores can therefore be safely
  inspected, drained, and deleted without leaving a registry-only record.

## 0.146.3 - 2026-07-27

- Route ``ProfileS3MultipartUploads`` through the production daemon storage
  dispatcher so the externally exposed S3 operation reaches its
  journal-backed implementation.

## 0.146.2 - 2026-07-27

- Keep standard S3 ``ListMultipartUploads`` compatible with historical
  committed journals: terminal work is omitted before applying the strict
  recoverable-journal schema, while malformed non-terminal work still fails
  closed.

## 0.146.1 - 2026-07-27

- Expose daemon-authoritative recoverable multipart journals through the
  standard S3 ``ListMultipartUploads`` operation. Receiving, completing, and
  retryable work remains visible; committed and aborted journals are omitted.

## 0.146.0 - 2026-07-27

- Decouple direct-S3 multipart completion from the caller's Unix socket.
  Completion now persists a deterministic daemon job identity and typed
  phase/progress state before a daemon-owned worker assembles, publishes,
  catalogues, and records the terminal receipt.
- Make repeated completion requests attach to the same durable operation,
  return committed receipts idempotently, resume retryable work after daemon
  restart, and keep abort and garbage collection away from accepted work.
- Poll completion through short-lived gateway requests so HTTP disconnects and
  GUI restarts no longer cancel multi-GiB publication. Committed receipt
  persistence remains authoritative even when redundant-part cleanup needs a
  later garbage-collection pass.

## 0.145.5 - 2026-07-27

- Establish one authoritative 0.146 MVP release-candidate dashboard with fixed
  scope, dependency-ordered EPICs, explicit deferrals, and commit-bound
  physical acceptance.
- Split nine newly oversized CLI, daemon, metadata, remote, Web, and
  workspace-host modules by responsibility without changing their public
  contracts or adding module-size exceptions.
- Correct release-readiness reporting for the now-available physical DASServer:
  physical x86_64 evidence is required and pending rather than blocked by an
  unavailable host.
- Repair stale ingest response fixtures and restore formatting, compilation,
  warning, and module-budget source gates.

## 0.145.4 - 2026-07-27

- Extend the daemon-owned local ``store contents --json`` inventory evidence
  with immutable object version and SHA-256 fields. Trusted local host
  adapters can now reject a same-key replacement instead of treating key and
  length alone as a readable representation. This is catalogue evidence only;
  it does not expose a provider listing or application credentials.

## 0.145.3 - 2026-07-27

- Reconcile store-global logical used bytes after every terminal
  application-authorized exact-object deletion, including an idempotent retry
  that repairs the provider-deleted/catalogue-present crash window.
- Compute the checked remainder in the same catalogue-withdrawal transaction
  across every profile namespace for the ObjectStore.
- Require capacity authority before provider mutation and serialize
  application upload settlement and deletion per ObjectStore so concurrent
  mutations cannot overwrite one another's ledger result.
- Propagate reconciliation failures while preserving safe exact-absence retry,
  with cross-namespace, other-store, failure/retry, and concurrency regression
  coverage.

## 0.145.2 - 2026-07-27

- Make completion-bound daemon uploads ignore caller AWS profiles and
  credentials, then resolve only the daemon-custodied credential matching the
  exact ObjectStore and bucket. This removes stale-profile authorization
  failures without exposing persistent Garage secrets.
- Treat an independently proven existing provider catalogue object/version as
  an exact completion replay and release the new capacity reservation instead
  of charging logical usage twice.
- Add regression coverage for credential replacement, profile-selector
  removal, provider catalogue replay detection, and replay-safe quota
  settlement.

## 0.145.1 - 2026-07-26

- Add an explicitly gated, disposable Linux loopback acceptance that exercises
  real ext4 project quotas, typed broker protocol, mergerfs aggregation,
  root-squashed NFS publication, bounded checkpoint inventory, restart
  inspection, fail-closed symlink handling, and marker-owned cleanup.
- Correct mergerfs process identity inspection to read the real command layout:
  the aggregate target is the trailing argument and the branch source list
  immediately precedes it. The previous positional assumption caused every
  newly mounted aggregate to fail closed despite a healthy mergerfs process.
- Give each managed mergerfs NFS export a deterministic, identity-derived
  numeric ``fsid`` so Linux ``exportfs`` can publish the FUSE aggregate while
  retaining host restriction, secure transport, and root squashing.

## 0.145.0 - 2026-07-26

- Add a typed daemon workspace-control contract and CLI commands for
  owner-scoped list/inspect, expiry reporting, cleanup planning, administrator
  closure/expiry, explicitly confirmed cleanup, and pre-release cancellation.
- Derive standalone authority from Unix peer credentials. Trusted root or the
  dedicated API service may delegate an already authenticated audience-bound
  actor; ordinary peers cannot spoof identities or administrator groups.
- Keep all lifecycle mutation behind ``dasobjectstored`` and preserve stable
  idempotency identities and request digests across retries.
- Add contract, authorization, confirmation, CLI parsing, and digest tests,
  including a regression guard for every current privileged broker protocol
  variant.
- Add an opt-in, read-only privileged Linux acceptance check for an existing
  synthetic ``codex-*`` workspace's mergerfs identity and root-squashed NFS
  export evidence.

## 0.144.0 - 2026-07-26

- Add governed compute-workspace closure with explicit evidence for detached
  clients, terminal operations, and completed promotion of every retained
  checkpoint. Closure and destructive cleanup remain separate audited actions.
- Report expired workspaces without automatically mutating or deleting them;
  provide an explicit audited expiry-application operation.
- Require the exact ``CLEAN WORKSPACE <workspace-id>`` confirmation before
  queuing cleanup, with durable operation identity and cancellation only before
  the external deletion boundary.
- Extend the root broker protocol to v7 with marker-owned cleanup. It preflights
  every branch before mutation, rejects symlinks and special files, and proves
  every managed branch absent before metadata and capacity claims are released.
- Add a restart-safe daemon cleanup worker and path-redacted recovery/expiry
  report. Ambiguous cancellation or filesystem evidence is retained for review.

## 0.143.1 - 2026-07-26

- Advance the live metadata compatibility marker to schema 0.12 when an
  existing appliance is upgraded for workspace promotion, without downgrading
  any future schema marker.

## 0.143.0 - 2026-07-26

- Add checkpoint-bound, manifest-driven single and bundle workspace promotion
  with exact member hashes, object identities, and immutable parent lineage.
- Extend the root-owned broker protocol to v6 with path-free, bounded promotion
  staging. The broker independently verifies workspace, checkpoint, promotion,
  mergerfs mount, managed ingest root, file type, size, and SHA-256 evidence.
- Route verified output through the normal SSD-first catalogue and durable HDD
  destage transaction using deterministic ingest identities and authoritative
  capacity reservations. Restart and exact request replay do not duplicate
  payload publication or capacity charges.
- Complete a bundle only after every required member has independent catalogue
  and destage evidence. Cancellation before publication restores the workspace;
  cancellation after partial immutable publication retains a `needs_review`
  record without deleting accepted objects.

## 0.142.0 - 2026-07-26

- Add daemon-owned registration of immutable compute-workspace checkpoints
  from a declared logical prefix, with root-broker protocol v5 inventory,
  explicit file and logical-byte bounds, deterministic SHA-256 manifests, and
  no caller-visible or caller-selected host paths.
- Require a ready, unattached aggregate; reject symlinks, non-regular entries,
  excessive depth, changing files, changed broker identities, and quota
  overflow before publishing checkpoint authority.
- Commit checkpoint manifests, members, unique-path logical accounting, and
  workspace generation atomically. Exact retries are idempotent, overlapping
  immutable checkpoints do not double count capacity, and failed registration
  leaves no partial authority.
- Add path-free workspace health and capacity reports combining registered
  checkpoint/materialization usage, quota headroom, branch, aggregate,
  attachment, and durable-operation evidence.

## 0.141.0 - 2026-07-26

- Add daemon-owned, durable workspace materialization workers that claim
  generation-fenced operations, renew leases, checkpoint bounded byte
  progress, and resume deterministic partial files after restart.
- Extend the root-owned broker protocol with catalogue-authoritative
  materialization inspection and 64 MiB copy steps. The broker independently
  resolves verified placements from live metadata and configured disk roots;
  callers cannot provide a physical source or destination path.
- Require a ready, unattached mergerfs workspace, verified matching object and
  placement checksums, logical quota admission, non-symlink source and
  destination components, fsync, full SHA-256 verification, and non-replacing
  atomic publication.
- Commit completed materialization and operation state atomically, retain
  conflicts for review, safely reclaim a proven post-publication duplicate
  partial, and package the root broker's read-only live-metadata authority.

## 0.140.0 - 2026-07-26

- Add typed, path-free NFSv4 attach, inspect, and detach operations to the
  root-owned workspace broker, with clients resolved exclusively through its
  administrator-owned private-network registry.
- Publish one exact root-squashed export fragment per workspace/client binding, validate the
  mergerfs identity first, reload exports atomically, restore state on reload
  failure, and refuse symlinks, foreign fragments, public clients, wildcard
  clients, and caller-selected export options.
- Reconcile durable workspace attachment intent after daemon restart, retain
  conflicting evidence for review, persist the resolved client and hardened
  option evidence, and package the NFS server and protected exports namespace
  on Debian and RPM systems.

## 0.139.0 - 2026-07-26

- Add typed mergerfs aggregate mount, inspection, recovery, and unmount
  operations to the root-owned workspace broker protocol.
- Require exact branch identity, ownership-marker, quota, mergerfs process,
  source-set, mount identity, and reviewed option evidence before publishing a
  workspace ready.
- Reconcile interrupted unmounted aggregates idempotently, retain foreign or
  conflicting mounts for review, persist aggregate identity transactionally,
  and package mergerfs plus the root-owned aggregate namespace.

## 0.138.0 - 2026-07-26

- Connect durable managed-workspace provision operations to the narrow
  root-owned host broker, using inspection-before-mutation, lease/generation
  fencing, durable path-free checkpoints, and exact marker/quota verification.
- Run a bounded daemon worker that reconciles new and restart-recovered
  replay-safe provision operations, publishes workspaces ready only after
  broker evidence succeeds, and retains ambiguous marker or filesystem state
  for review without destructive rollback.
- Persist a path-redacted startup recovery report under daemon state for
  operator inspection, and expose the previously omitted opaque branch
  identity in reservation snapshots.

## 0.137.1 - 2026-07-26

- Add daemon-owned, endpoint-kind-specific connection testing with bounded
  DNS, TCP, TLS/HTTP, DASObjectStore identity, S3 semantics, and NFS service
  evidence persisted into the authoritative endpoint registry.
- Add authenticated CLI and Web connection-test actions with typed, safe,
  retry-aware evidence; browsers can no longer imply validation from their own
  reachability.

## 0.137.0 - 2026-07-26

- Replace ambiguous historical remote sessions with one canonical
  appliance/ObjectStore binding shared by HTTPS control and temporary S3
  credentials.
- Commit remote authentication as immutable generations behind an atomic state
  pointer, automatically migrate and archive legacy configuration, and add
  secret-free ``config doctor`` and dry-run/apply repair workflows.
- Make reauthentication verify both S3 and HTTPS readiness before committing,
  roll back staged AWS profile changes on failure, bind sessions to the
  server-returned appliance identity and enrolled certificate, and renew the
  same coherent generation.

## 0.136.2 - 2026-07-26

- Preserve typed daemon and catalogue failures across the authenticated HTTPS
  remote-control boundary, including explicit retryability and response/log
  correlation IDs instead of an ambiguous blanket 503.
- Give remote catalogue calls a five-second daemon idle deadline so SQLite's
  bounded three-second lock wait can complete and report ``catalogue_locked``
  without being preempted by the API bridge.

## 0.136.1 - 2026-07-26

- Preserve the shared ``/run/dasobjectstore`` runtime directory across daemon
  restarts and recreate the workspace-host socket after package service
  restarts, preventing an active-but-unreachable unlinked listener.

## 0.136.0 - 2026-07-26

- Add the root-owned, socket-activated managed-workspace host broker with a
  versioned typed protocol, administrator-configured disk roots, conservative
  identity validation, bounded requests, and no arbitrary path or command
  surface.
- Add exact branch ownership markers, idempotent provision/inspect operations,
  fail-closed recovery states, and rollback restricted to empty branches with
  matching ownership evidence.
- Allocate unique Linux project identities transactionally, distribute each
  workspace's logical quota across its branches, and require verified project
  inheritance and hard quota application before publishing a branch.
- Package the hardened broker service/socket and quota dependency for DEB and
  RPM installations, with an empty default root registry and operator guidance.
- Upgrade live metadata to schema 0.10 for project identity and branch-quota
  authority while preserving nullable legacy reservations for explicit
  reconciliation.

## 0.135.0 - 2026-07-26

- Add the authoritative SQLite operation repository for managed-workspace
  provisioning, materialization, promotion, and cleanup, with idempotent request
  identities, bounded attempts, renewable worker leases, owner/generation
  fencing, monotonic progress, cancellation, and terminal-result persistence.
- Add append-only, path-free durable checkpoints and fail-closed restart
  recovery: only explicitly idempotent work or a proven resumable checkpoint is
  returned to the queue; ambiguous external effects and exhausted attempts
  require operator review.
- Upgrade live metadata to schema 0.9 while retaining an idempotent additive
  upgrade path for existing operation tables.

## 0.134.0 - 2026-07-25

- Add first-contact TLS certificate enrollment to
  ``dasobjectstore-remote authenticate``: probe only the TLS handshake, display
  certificate identity and validity, require default-deny interactive approval,
  or compare an independently supplied SHA-256 fingerprint in constant time
  before prompting for or transmitting credentials.
- Persist endpoint- and appliance-bound trust as one locked, atomically replaced
  private record; detect certificate changes, preserve explicit legacy
  localhost-only enrollment, and make authenticated control/renewal consume the
  same enrolled TLS-name policy.
- Add ``trust inspect``, ``trust list``, ``trust remove``, and independently
  fingerprinted ``trust rotate`` operations without exposing certificate PEM or
  session credentials in command output.

## 0.133.0 - 2026-07-25

- Add live-metadata schema 0.8 and one durable per-disk physical-capacity claim
  authority shared by workspace reservations, ordinary HDD ingest, asynchronous
  destage, repair/rebalancing, and disk evacuation.
- Subtract outstanding claims before disk selection, revalidate eligibility and
  capacity under an immediate transaction, renew identical claims after worker
  restart, reject conflicting ownership, and retain claims across ambiguous
  partial writes.
- Release ordinary ingest claims only after immutable object metadata commits,
  release destage claims atomically with verified HDD placement promotion, and
  wrap background relocation in the same fail-closed admission boundary.

## 0.132.1 - 2026-07-25

- Add the authoritative SQLite compute-workspace repository with immediate
  transactions for atomic aggregate reservations, request replay/conflict
  protection, healthy disk and writable pool enforcement, per-disk active
  reservation accounting, generation-checked lifecycle transitions, and
  path-redacted inspect/list records.
- Cover concurrent admission, stale measurements, insufficient capacity,
  unhealthy and draining disks, read-only pools, idempotent retries, invalid
  transitions, and report redaction with synthetic regression tests.

## 0.132.0 - 2026-07-25

- Establish the first-class managed compute workspace architecture with a
  distinct mutable lifecycle, aggregate healthy-disk capacity planning, and
  additive live SQLite schema 0.7 for reservations, durable operations,
  attachments, materializations, checkpoints, promotions, and audit events.
- Document the privileged Linux host-broker, version-gated mergerfs, NFSv4,
  project-quota, restart-recovery, security, promotion, and cleanup boundaries
  that must be satisfied before workspace mutation is enabled.

## 0.131.1 - 2026-07-25

- Select the Rustls ring provider explicitly at standalone-server startup so
  the Web and direct-S3 listeners remain available when dependencies enable
  more than one compiled crypto provider.

## 0.131.0 - 2026-07-25

- Make password-authenticated remote access consume a complete,
  server-authoritative S3 connection descriptor instead of reconstructing an
  endpoint from the authentication host or assuming port 3900.
- Add optional safe AWS profile installation to
  ``dasobjectstore-remote authenticate`` with conflict protection, environment
  path support, locked atomic writes, profile-level endpoints, bounded bucket
  verification, and non-secret ``s3 status`` diagnostics.
- Remove credentials from all authenticate JSON/text output and require
  explicit verified CA material for first contact instead of probing an
  inferred S3 listener.

## 0.130.1 - 2026-07-25

- Stop DEB/RPM package upgrades from recursively rewriting live SSD/HDD payload
  ownership and permissions. Maintainer scripts now repair only managed root
  and namespace-marker ownership, avoiding concurrent-ingest races and leaving
  legacy tree adoption to the explicit daemon reconciliation workflow.

## 0.130.0 - 2026-07-25

- Add a no-SSH remote control plane for store readiness, bounded authoritative
  object snapshots, exact payload-group settlement, idempotent S3
  reconciliation, and operation polling while retaining standard S3 as the
  payload data plane.
- Scope every HTTPS control request to an explicit EasyConnect ObjectStore,
  key-prefix, and operation capability; legacy sessions fail closed and
  temporary credentials remain renewable without exposing provider secrets.
- Validate remote reconciliation payload groups against all three required
  keys, exact payload size, and SHA-256 before catalogue acknowledgement, and
  derive stable operation identities from caller idempotency keys.
- Add a 20,000-object SQLite inventory regression fixture, stable path-free JSON
  contracts, pinned-CA remote CLI commands, and SSH-to-HTTPS migration guidance.

## 0.129.1 - 2026-07-25

- Fix direct-S3 multipart completion so healthy multi-gigabyte publication is
  not terminated by the 1.5-second control-plane Unix-socket idle deadline.
- Isolate multipart completion from routine control-plane bridge capacity while
  retaining a generous, size-aware bounded overall deadline.
- Preserve typed daemon completion conflicts and capacity pressure through the
  HTTP adapter and map them to deterministic S3-compatible errors.

## 0.129.0 - 2026-07-24

- Add daemon-owned idle storage assurance for verified evacuation, fractional
  enclosure rebalancing, and periodic checksum scrubbing.
- Keep relocation crash-safe through copy/hash/fsync before transactional
  placement promotion and source removal; yield to primary ingest work.
- Withdraw verification and mark the object degraded and disk suspect when a
  background scrub finds a checksum mismatch.

## 0.128.2 - 2026-07-24

- Resume an unexpired same-worker destage lease without consuming another
  retry, including when the interrupted attempt is already at its retry limit.

## 0.128.1 - 2026-07-24

- Allow a restarted daemon to reclaim an unexpired destage lease owned by the
  same logical appliance worker, while retaining lease exclusion between
  distinct workers.

## 0.128.0 - 2026-07-24

- Make direct-S3 multipart completion restart-safe and idempotent with durable
  completion intent and receipt state, a size-aware gateway deadline, and
  abort exclusion after completion starts.
- Apply one authoritative unbounded-capacity adapter to multipart and direct
  PUT, including tiny sidecars.
- Reject SSD acknowledgement when required HDD copies cannot fit, and rank
  eligible HDD targets by greatest fractional free capacity rather than
  lexical discovery order or absolute free bytes.
- Project matching portable profile and native direct-S3 catalogue evidence as
  one authoritative object while retaining both metadata and payload evidence.

## 0.127.1 - 2026-07-24

- Route direct-S3 multipart abort requests into the daemon storage handler so
  aborted reservations transition durably before daemon-owned reclamation.

## 0.127.0 - 2026-07-24

- Add provider-stream protocol v2 admission acknowledgements so direct-S3 PUT
  and multipart bodies are not consumed until the daemon has reserved a data
  lane; retain v1 upload compatibility.
- Derive provider-upload socket capacity from the daemon ingest resource
  policy, isolate it from ordinary ingest, control, and priority cancellation
  lanes, and preserve the daemon's ``server_busy`` response as S3 ``SlowDown``
  with ``Retry-After``.
- Serialize multipart journal mutation with reservation leases and let daemon
  garbage collection reclaim only explicitly aborted, inactive,
  store-matched uploads while retaining resumable and ambiguous state.
- Safely evict settled direct-S3 SSD objects by unlinking only the exact
  store-private payload and pruning empty parents within its validated objects
  root, without applying ingest-job directory deletion to profile objects.

## 0.126.4 - 2026-07-24

- Persist direct S3 catalogue objects with the canonical ``naive`` object type
  and retain read compatibility for the invalid store-class values written by
  earlier EasyConnect builds.

## 0.126.3 - 2026-07-24

- Classify arbitrary EasyConnect S3 payloads as the canonical ``naive``
  object type rather than confusing an ObjectStore retention class with an
  object format.
- Recover already queued S3 payloads carrying the legacy store-class value as
  ``naive`` so they can durably destage instead of remaining indefinitely on
  SSD.

## 0.126.2 - 2026-07-24

- Apply managed-pool capacity resolution consistently to direct S3 HEAD,
  verification, health, and provider-stream discovery after an appliance
  multipart upload is accepted.

## 0.126.1 - 2026-07-24

- Let direct S3 ingress on appliance and drive profiles use the authoritative
  managed-pool capacity provider when the store intentionally has no logical
  quota, instead of rejecting multipart completion as an unbounded folder.

## 0.126.0 - 2026-07-24

- Replace EasyConnect's unsafe managed-Garage credential passthrough with
  daemon-generated, eight-hour temporary S3 credentials scoped to one exact
  ObjectStore and bucket.
- Enforce the signed S3 session token, expiry, revocation, read/write grant,
  and bucket scope at the direct S3 gateway; renewal atomically rotates both
  S3 credentials and the renewal-only token.
- Persist temporary session material with ``0700`` directory and ``0600`` file
  permissions, while leaving the daemon-custodied Garage secret undisclosed.
- Add password-authenticated standalone-local-user session issuance and
  renewal routes, and securely persist the issued remote-client context.
- Export the public appliance certificate through the direct gateway, with a
  SHA-256 fingerprint, interactive first-use verification, and per-appliance
  certificate pinning before the remote client requests or transmits a
  password.

## 0.125.2 - 2026-07-24

- Register the standalone server configuration as a Debian conffile so APT
  upgrades preserve operator-owned listener, TLS, authentication, and direct
  S3 gateway settings instead of silently restoring packaged defaults.

## 0.125.1 - 2026-07-24

- Authorize the dedicated packaged Web/S3 Unix peer for path-free,
  store-scoped profile operations after the adapter has authenticated and
  resolved the exact bucket credential. Ordinary local users continue to
  require the configured reader/writer groups.

## 0.125.0 - 2026-07-24

- Unify native ingest and the public S3 namespace with an additive live
  catalogue binding from ObjectStore/key/version to the immutable native
  object identity.
- Publish the binding atomically with verified SSD acknowledgement and HDD
  destage work, and safely backfill only unambiguous historic native objects
  during daemon startup without copying payload bytes.
- Serve S3 LIST, HEAD, GET, and range GET from catalogue-authorized verified
  SSD/HDD placements; known unavailable objects return a retryable service
  error, while immutable key conflicts fail closed instead of falling through
  to Garage or creating a second authoritative copy.
- Fail S3 deletion of catalogue-native objects closed and direct operators to
  the evidence-bound DASObjectStore deletion workflow, preventing namespace
  withdrawal while authoritative native copies or destage state remain.

## 0.124.0 - 2026-07-23

- Add a distinct application ``delete`` operation and a strict exact-object
  deletion request/response contract for paired integrations.
- Verify ObjectStore, object ID/version, size, SHA-256, Garage bucket/key, and
  provider metadata before deletion; verify provider absence before atomically
  withdrawing the matching authoritative catalogue row.
- Treat exact provider/catalogue absence as idempotent success, reject stale or
  uncatalogued provider evidence before mutation, and emit a redacted
  application audit event.

## 0.123.3 - 2026-07-23

- Short-circuit an exact-key reconciliation before provider credentials,
  listing, or download when the live catalogue already contains that exact
  object. Verified HDD state reports ``already_durable``; unsettled catalogue
  state remains ``retained_unsafe`` while destage completes.

## 0.123.2 - 2026-07-23

- Reclaim an adopted reconciliation checkpoint through a dedicated
  proof-gated daemon path. Generic garbage collection continues to reject
  hard-linked trees, while completed-snapshot adoption may unlink its source
  checkpoint only after verifying the surviving managed SSD link.

## 0.123.1 - 2026-07-23

- Place adopted snapshot objects under their deterministic reconciliation
  ingest identities instead of the legacy object-derived staging identity.
  This safely bypasses retained, incomplete legacy ingest payloads while
  preserving them for the existing ingest garbage collector.

## 0.123.0 - 2026-07-23

- Adopt complete, unaccepted remote-S3 reconciliation snapshots into the
  normal managed SSD catalogue by deterministic hard link, without contacting
  the provider or transferring the payload a second time.
- Make completed-snapshot recovery restart-safe and idempotent, verify source
  revisions, sizes, regular-file boundaries, SHA-256 sidecars, immutable ingest
  identity, and the surviving managed SSD payload before publication.
- Report completed reconciliation recovery as
  ``completed_snapshot_adopted``, ``already_durable``, ``retained_unsafe``, or
  ``reclaimed`` and retain the source checkpoint until independent catalogue
  durability proof permits daemon-owned garbage collection.

## 0.122.0 - 2026-07-19

- Make application public-credential enrollment identity-bound: reject
  orphaned descriptors, cross-identity identifiers and fingerprint reuse,
  lifetimes outside the identity, and algorithm/credential-kind confusion
  before dry-run acceptance or registry mutation.
- Require asymmetric enrollment to include bounded canonical public material
  whose SHA-256 fingerprint and algorithm encoding agree; mTLS enrollment
  accepts only a CA-verified certificate fingerprint and never certificate or
  private-key material.
- Return a non-secret enrollment record identifying the application, key,
  algorithm, fingerprint, lifetime, transport, activation state, and rotation
  support while explicitly confirming that no private material was received.

## 0.121.1 - 2026-07-19

- Include the latest verified provider-profile object versions in
  ``dasobjectstore store contents`` so an authoritative remote Garage commit is
  not falsely reported as absent.
- Deduplicate provider-profile and locally landed rows by logical object key,
  retaining the local settled row when both authorities describe the same key.
- Fail closed on malformed or identity-mismatched profile catalogue rows and
  preserve the existing bounded prefix and regular-expression filters.

## 0.121.0 - 2026-07-19

- Admit the approved Ergasterion split-authority bridge as a dynamically
  evaluated `ergasterion.object-store-binding.v1` scope source for daemon-owned
  application identities. Every exchange now fails closed on absent, expired,
  mismatched, cross-store, cross-prefix, excessive-operation, or excessive-byte
  binding scope before provider access.
- Return a versioned, non-secret registration record for governed identities,
  publishing the audience, audit purpose, operation vocabulary, dynamic scope
  constraints, bounded lifetime/renewal/revocation policy, safe denial reason,
  and rotation/incident/deprovisioning procedures without credentials or
  storage implementation details.
- Set the initial Ergasterion governed-read registration ceiling to 64 GiB per
  object and 256 GiB aggregate per short-lived capability; callers must request
  an explicit equal-or-smaller limit and may never infer an unbounded default.

## 0.120.1 - 2026-07-19

- Reuse existing catalogue and placement checksum proof during store-scoped
  recovery, avoiding unnecessary multi-terabyte rehashing of objects already
  in `HddCopyVerified` state while still hashing every missing or unsettled
  placement before promotion.

## 0.120.0 - 2026-07-19

- Add safe store-scoped appliance metadata recovery: hash every selected HDD
  placement, hard-fail same-size content disagreement, preserve unrelated live
  stores transactionally, and promote recovered objects only as
  `HddCopyVerified` with a consistent SQLite backup.
- Keep smaller partial duplicates excluded and explicitly reported for later
  quarantine rather than selecting them as authoritative payloads.

## 0.119.1 - 2026-07-19

- Reclaim every completed remote-S3 reconciliation snapshot after independent
  managed-placement proof instead of retaining one payload checkpoint for each
  unique manifest, which allowed progressive prefix uploads to accumulate
  unbounded duplicate SSD data.
- Run the proof-based collector before and after each S3 reconciliation and
  hard-fail further staging growth when completed, non-resumable data cannot be
  classified and reclaimed. Incomplete resumable checkpoints remain protected.
- Add regression coverage for changing progressive upload windows, active and
  incomplete checkpoints, unproven durability, and the staging growth bound.

## 0.119.0 - 2026-07-19

- Add an opt-in DASObjectStore-owned, AWS Signature V4 S3 ingress gateway that
  streams ordinary PUT and multipart parts directly into store-private managed
  SSD namespaces, with bounded backpressure and daemon-owned capacity policy.
- Make SSD acknowledgement transactional with catalogue visibility, verified
  SSD placement, a durable `remote_s3` ingest record, and the HDD destage job;
  retain strict waiting semantics for `AfterHddPlacement`.
- Serve authenticated LIST, HEAD, GET, and ranged GET from the authoritative
  profile catalogue, and provide idempotent multipart completion and abort.
- Support atomic cumulative multipart reservation growth and private Garage
  publication (`host:3901` to retained `container:3900`) for safe opt-in rollout
  and rollback without rewriting Garage configuration or provider data.
- Document the integration decision, threat and failure analysis, appliance
  migration, rollback, recovery, acceptance, and performance evidence process.

## 0.118.2 - 2026-07-19

- Resolve startup capacity-reservation lease maintenance through the same
  shared appliance-pool fallback used by capacity readiness, rather than
  requiring every appliance ObjectStore to have a private profile binding.
- Scope multipart lease discovery by manifest store identity within a shared
  appliance root, while continuing to fail closed on malformed journals or
  reservation-directory identity mismatches.

## 0.118.1 - 2026-07-19

- Permit multiple ObjectStores to bind to the same named appliance pool root
  while retaining strict cross-store overlap rejection for folder, drive, and
  staging paths. This allows legacy enclosure stores to receive their proper
  appliance profile binding without manufacturing per-store host paths.

## 0.118.0 - 2026-07-19

- Add a default asynchronous daemon-start garbage collector for completed
  reconciliation snapshots, terminal ingest staging, and explicitly marked
  performance-test payloads. Every apply pass repeats a dry-run inventory and
  fails closed unless catalogue, placement, ownership, and filesystem safety
  proofs all pass.
- Retain incomplete resumable manifests,
  active jobs, requested performance artifacts, and all legacy or ambiguous
  data. Journal collection evidence and publish path-free retained reasons,
  reclaimed capacity, and failures through Live Status.
- Mark new performance-test namespaces with a versioned ownership record so
  abandoned terminal artifacts can be distinguished safely from unrelated
  data.

## 0.117.0 - 2026-07-19

- Implement store-selectable asynchronous ``AfterSsdIngest`` acknowledgement.
  Catalogue visibility, the verified synchronized SSD placement, and a durable
  HDD destage job now commit atomically before path-free per-object completion
  evidence permits a client to release its local copy.
- Add a restart-safe, leased and fair HDD destage worker with bounded retries,
  explicit failure/review states, atomic verified-placement promotion, and a
  separate guarded SSD eviction pass.
- Keep queued SSD-only objects visible and downloadable through Object Browser,
  reuse complete reconciliation staging after proven SSD acknowledgement, and
  reject intake when a complete file would violate the critical SSD reserve.

## 0.116.1 - 2026-07-19

- Correct Live Status HDD settlement route labels, improve connected-host
  readability on narrow screens, and add deterministic desktop/mobile visual
  regression coverage for the dashboard, its detail pane, and sequenced
  throughput traces.

## 0.116.0 - 2026-07-19

- Add an authenticated Live Status Web workspace backed by the daemon's
  authoritative ingest progress stream, showing active appliance connections,
  host-to-ObjectStore writers, SSD ingress, HDD settlement targets and phases,
  current throughput, queue attention, and recent completion evidence.
- Publish one privacy-preserving, monotonically sequenced daemon snapshot and
  refresh it through a single-flight one-second browser loop. The interface
  rejects out-of-order snapshots, retains the last good state through transient
  failures, and keeps stable keyed rows and fixed chart geometry to avoid
  display jitter.
- Keep client source paths, full object namespaces, Unix UIDs, transport
  diagnostics, credentials, and session material outside the Web contract.

## 0.115.0 - 2026-07-19

- Replace the packaged daemon's accidental two-transaction ingest ceiling
  with a bounded automatic limit derived from effective CPU, memory, and I/O
  capacity; the default remains conservative and never exceeds 16 concurrent
  transactions.
- Add the optional daemon configuration field
  ``ingest_resource_policy.max_concurrent_transactions``. Explicit limits are
  validated in the range 1 through 16 and remain subordinate to resource
  safety budgets.
- Use the same budget derivation for configured and fallback ingest gates,
  removing their previous admission inconsistency.

## 0.114.11 - 2026-07-19

- Continue directory ingest after an individual source file cannot be read,
  journaling the unreadable path while preserving and settling every readable
  object; the completed command reports an explicit partial failure instead of
  silently claiming full recovery.
- Keep SSD staging, HDD placement, progress-delivery, and metadata-commit
  failures fail-fast so recovery behavior cannot weaken managed-storage
  guarantees.

## 0.114.10 - 2026-07-18

- Align the Monas adapter and Web UI on Prosopikon's persisted authority UUID
  contract so a composed Monas process uses one compatible authority type and
  can bind product context to the same issuer, principal, and session IDs.

## 0.114.9 - 2026-07-18

- Resolve Monas host sessions to immutable Prosopikon principal and session
  UUIDs before constructing the audience-bound DASObjectStore actor context;
  unmigrated and revoked compatibility sessions now fail closed.

## 0.114.8 - 2026-07-18

- Pin the Monas integration and Web UI to the published Prosopikon immutable
  identity contract so downstream hosts compile against one authority-store
  type instead of resolving a private sibling checkout or a second legacy
  Prosopikon revision.

## 0.114.7 - 2026-07-17

- Honour explicit ``--strict`` conflict policy selection for daemon ingest and
  direct-import requests instead of silently using the default force policy.

## 0.114.6 - 2026-07-17

- Always grant the packaged daemon recursive read-only ACL access to the
  explicitly selected ingest source tree, including private payload files
  beneath an already traversable directory.

## 0.114.5 - 2026-07-17

- Honour the requested Home telemetry window on the authenticated appliance
  route and default the browser to the one-day view, keeping the current day's
  physical disk writes visible after they age beyond the one-hour window.

## 0.114.4 - 2026-07-17

- Make live Home throughput visible in sub-day windows by aggregating the
  retained disk-IO samples into five-minute or hourly chart intervals instead
  of collapsing a whole day into one non-rendering point. Scale low-volume
  intervals to their observed range and label the evidence as physical writes.

## 0.114.3 - 2026-07-17

- Allow daemon-submitted remote uploads to carry a reviewed logical
  ObjectStore name and its distinct provider bucket binding, so authoritative
  catalogue settlement does not require S3-compatible logical names.

## 0.114.2 - 2026-07-17

- Simplify ObjectStore file rows to name/type, size, state, modified time, and
  actions. Move lifecycle, copy, object identity, and disk-placement evidence
  into an on-demand Details disclosure and remove oversized placement capsules
  from the default browsing view.

## 0.114.1 - 2026-07-17

- Put a compact disk-and-label Browse capsule directly on every ObjectStore
  inventory row and open the selected store's object browser in a wide,
  hovering task pane instead of appending it below the registry.
- Keep browsing scoped to the row that launched it, remove the redundant
  endpoint selector, and retain search, sorting, navigation, placement
  evidence, and downloads inside the pane.

## 0.114.0 - 2026-07-17

- Recast the Endpoints workspace as operator-facing Connections: a compact
  inventory explains type, ObjectStore consumers, health, and validation age,
  while click-open detail panes keep protocol identifiers secondary.
- Replace raw binding entry with live ObjectStore selection, generate binding
  identity, and prevent the Web form from declaring its own validation result.
  New connections remain pending until daemon-owned evidence is available.

## 0.113.0 - 2026-07-17

- Add accessible client-side sorting to the ObjectStore resource index for
  identity, numeric capacity, object count, and last activity, keeping missing
  evidence after measured values in both directions.
- Recast Enclosures as a compact inventory-first resource index with transient
  hardware-detail and daemon-owned preparation panes while preserving every
  destructive-format safeguard and job control.

## 0.112.0 - 2026-07-17

- Recast the ObjectStores Web workspace as a compact inventory-first resource
  index with click- and keyboard-opened detail/task panes for evidence,
  creation, browsing, upload, SubObject definition, and policy editing.
- Keep unavailable capacity honest, remove the three permanent workflow cards,
  and add responsive, page-owned styling aligned with the Mnemosyne interface
  language.

## 0.111.4 - 2026-07-17

- Make Linux CLI and Web listing consumers read the daemon-owned mutable store
  registry under ``/var/lib`` so newly created ObjectStores appear immediately
  instead of being hidden by the stale pre-migration ``/etc`` snapshot.

## 0.111.3 - 2026-07-17

- Preserve dotted third-party dataset identifiers, including ``ont-open-data``
  names, when creating ObjectStores through the daemon while continuing to
  reject unsafe path and namespace characters.

## 0.111.2 - 2026-07-17

- Queue concurrent Web bootstrap asset reads instead of returning empty 503
  responses, and keep a visible startup shell until the WASM application is
  ready.
- Restore the canonical Mnemosyne footer wordmark, partial-mark colours, and
  left-aligned product/version composition.
- Replace per-object SQLite catalogue inspection with two bulk read-only
  queries so large ObjectStores remain within the daemon bridge deadline.
- Move the daemon-owned mutable store registry from read-only ``/etc`` into
  ``/var/lib/dasobjectstore``, migrate existing definitions during package
  configuration, and return a typed final response for control-handler errors.
- Require APT-managed Debian installations, repair package-script portability,
  and remove the unnecessary ripgrep dependency from the build lock check.
- Consume the portfolio Prosopikon crates from their shared workspace source.

## 0.111.1 - 2026-07-16

- Make application-upload quota settlement restart-safe with durable
  ``reserved``, ``prepared``, and ``committed`` states. Exact retries inspect
  the daemon ledger to finish a pre-commit interruption or recognize the
  post-commit/pre-replay crash window without charging twice.

## 0.111.0 - 2026-07-16

- Reserve daemon-owned logical capacity before issuing an application upload
  completion capability, persist the reservation binding without credentials,
  and settle it only after provider verification and catalogue publication.
- Reject completion capabilities without capacity authority and keep a
  catalogue-failed reservation available for the existing safe retry path.

- Keep local Docker Garage listeners aligned with a non-default
  ``DASOBJECTSTORE_LOCAL_API_PORT`` and validate its four-port range.
- Provision the local folder-profile binding before remote uploads so daemon
  capacity admission resolves the canonical managed backend.
- Join the local daemon to its Garage network and preserve the signing region
  for provider completion verification.
- Carry the configured S3 region in daemon-submitted remote upload jobs so
  upload and authoritative ``head-object`` verification sign consistently.
- Allow store creation to set a finite logical capacity and backend reserve;
  local Docker uses the same policy for its store definition and binding.
- Persist the local Docker live object catalogue in the mounted daemon state
  instead of the unavailable appliance SSD default.
- Reconcile an accepted profile binding into the live metadata catalogue from
  the daemon-owned store definition before the first remote completion.
- Derive remote-upload provenance and placement identity from immutable object
  and checksum data so identical retries converge instead of conflicting on a
  transient upload job ID.

- Package the version-matched remote completion client and digest-pinned AWS
  CLI in the local Docker authority image so macOS consumers can execute next
  to the daemon socket instead of relying on unsupported bind-mounted Unix
  socket connectivity.

## 0.110.0 - 2026-07-16

- Add path-free ``active``, ``retiring``, ``retired``, and ``recovering``
  lifecycle projections to profile diagnostics and readiness responses, with
  backward-compatible ``active`` defaults for older payloads.
- Keep retained profiles inspectable while blocking readiness, suppress
  expected shared-catalogue drift noise outside the active state, and render
  precise retry/reactivation guidance in CLI diagnostics and readiness output.

## 0.109.0 - 2026-07-16

- Add supported, source-preserving profile reactivation through ``store repair
  PROFILE --apply``. The daemon reopens retained private authority, republishes
  the exact shared catalogue, and only then makes the binding active.
- Make reactivation restart-safe with a durable fail-closed ``recovering``
  phase. Daemon startup completes interrupted catalogue publication before
  restoring data-plane access; dry-run remains non-mutating and drive profiles
  remain explicitly unsupported until live identity acceptance is available.

## 0.108.1 - 2026-07-16

- Make profile retirement restart-safe with a durable fail-closed ``retiring``
  state published before shared-catalogue withdrawal. Daemon startup now
  completes interrupted withdrawals and final tombstones before active profile
  catalogue recovery, while retaining all private payload and quota state.

## 0.108.0 - 2026-07-16

- Add daemon-owned, source-preserving profile retirement through confirmed
  `store delete`: shared catalogue visibility is withdrawn transactionally,
  the binding is durably tombstoned, and private payload, catalogue, quota,
  and registry state remains available for a future recovery or purge flow.
- Make profile retirement previews read-only and retries idempotent, while
  continuing to reject appliance-style `store drain` for profile stores.

## 0.107.1 - 2026-07-16

- Fail profile-bound `store drain` and `store delete` closed before appliance
  metadata or registry mutation, preventing partial lifecycle teardown.

## 0.107.0 - 2026-07-16

- Expose daemon-owned profile diagnostics through `store profile-diagnostics`
  with JSON and path-free operator output for catalogue/backend drift counts
  and actionable repair guidance.

## 0.106.0 - 2026-07-16

- Route targeted bounded-folder `store repair` through daemon-owned catalogue
  comparison and exact shared-SQLite republication, with read-only dry-run and
  administrator-confirmed apply behavior.
- Reject combining profile catalogue repair with Garage reconciliation and
  keep backend paths out of the repair report.

## 0.105.0 - 2026-07-16

- Make profile readiness compare the complete authoritative private catalogue
  with the shared-SQLite namespace and report split or unavailable metadata as
  an explicit release blocker.
- Add a read-only exact-snapshot comparison that never creates or repairs
  metadata while evaluating readiness.

## 0.104.0 - 2026-07-16

- Recover incomplete profile/shared-catalogue publications automatically at
  packaged-daemon startup, republishing the current private catalogue as the
  authority and removing superseded incomplete journals only after success.
- Fail daemon startup closed when a bound profile with pending publication
  cannot be validated or republished.

## 0.103.0 - 2026-07-16

- Route the existing profile-S3 DELETE contract through the production daemon
  dispatcher and publish deletions to shared SQLite before acknowledging them.
- Give profile-S3 catalogue snapshots content-derived replay identities and
  atomically remove shared namespace rows absent from an exact authoritative
  snapshot, while preserving additive migration/import semantics.

## 0.102.0 - 2026-07-16

- Publish normal profile-backed single-object PUT and multipart completion
  snapshots into daemon-owned shared SQLite before acknowledging success.
- Retain a private restart-reconcilable handoff journal across the
  profile-catalogue/shared-metadata crash window, and fail closed without a
  false client acknowledgement when shared publication fails.

## 0.101.0 - 2026-07-16

- Make daemon profile provisioning rollback-safe across the profile-binding
  registry, newly initialized quota ledger, and optional ObjectStore definition
  when late publication fails.
- Refuse rollback of non-empty ledgers or bindings changed by another request,
  and reject idempotent capacity initialization when the persisted policy does
  not match the requested policy.

## 0.100.0 - 2026-07-16

- Publish daemon-authoritative ObjectBrowser download sources so clients know
  whether a file can be read from a verified settled HDD copy or the bounded
  provider stream without inferring capability from placement badges.
- Enable provider-backed downloads in the supported Web console while keeping
  unavailable, unregistered, and unsupported profile objects fail-closed.

## 0.99.0 - 2026-07-16

- Extend authenticated ObjectStore file downloads to fall back to the bounded,
  path-free daemon provider stream when an object has no verified settled HDD
  placement, with folder profiles as the first supported backend.
- Carry and reauthorize the delegated OS actor at the provider-stream boundary,
  preserve range and checksum conditions, propagate cancellation through
  bounded backpressure, and keep permission denials and unsafe paths fail-closed.

## 0.98.0 - 2026-07-16

- Add same-commit surrogate authority-switch acceptance proving migrated Monas
  composition, Monas-side revocation, retained-source rollback authentication,
  and absence of browser-bearer export; require its evidence in local release
  readiness.

## 0.97.0 - 2026-07-16

- Add the packaged ``dasobjectstore-auth-migrate`` utility for dry-run-first,
  rollback-safe migration of the existing Prosopikon-compatible intrinsic
  registry into a distinct Monas authentication root.
- Validate the source schema, reject symlinks and conflicting targets, require
  exact confirmation, copy the complete registry atomically with mode 0600,
  retain the source, and persist checksum/provenance evidence. Interrupted
  identical replays are idempotent; browser reauthentication remains explicit.

## 0.96.0 - 2026-07-16

- Map Monas standalone subjects into the appliance-local OS identity namespace
  for dashboards, administration, EasyConnect, and ObjectStore browsing, so
  embedded hosting preserves direct standalone policy semantics.
- Derive groups and sudo-administrator status afresh from the OS and ignore
  host roles for storage authorization. Synoptikon identities continue to fail
  closed until an explicit central-to-local identity mapping is configured.
- Pin Monas ``0.6.0`` commit ``adfbef19e1e8bad0e503dcdf8584b7a7b0131020``;
  mounted-router and browser acceptance cover CSRF wiring, ordinary/admin OS
  policy, current version provenance, and expired-session login return.

## 0.95.0 - 2026-07-16

- Enforce a synchronizer-token CSRF boundary on every federated host mutation
  for both Monas and Synoptikon composition. The token is bound to the live
  host session, never grants storage authority, and missing or mismatched
  values fail with HTTP 403.
- Return the same-origin CSRF token from the authenticated host-session
  endpoint and keep it only in Yew process memory; federated JSON and report
  mutation requests attach it automatically and clear it on invalidation or
  logout.
- Add mounted-router regression coverage for missing, incorrect, and valid
  Monas and Synoptikon CSRF tokens while preserving live-session verification.

## 0.94.0 - 2026-07-16

- Add a typed federated host-session endpoint and Yew host mode selected by a
  host-owned HTML marker, with no DAS bearer stored in the browser.
- Redirect missing/expired federated sessions to host login, delegate logout
  to the host, and retain intrinsic login only for compatibility standalone
  pages without a host marker.
- Allow Monas-owned Web routes and the DASObjectStore operational API to share
  one fail-closed in-process Prosopikon middleware boundary.
- Pin Monas ``0.5.0`` commit ``8dd7bda1007f74975e9000756ccf85acba72ce4d``,
  which serves the real federated Yew bundle and passes browser deep-link,
  login-return, logout/revocation, and 390 px no-overflow acceptance.

## 0.93.0 - 2026-07-16

- Replace the sibling-path Prosopikon dependency with exact Git commit
  ``c1dd477270e3ab34f5444e2c0565af845a930a70`` so clean host checkouts compile
  one compatible authentication-store type.
- Pin Monas ``0.4.0`` commit ``219038a168005f304cabf179b35c8e063fdee5ff``,
  which mounts the DASObjectStore operational API in process and proves live
  EasyConnect access, absence of intrinsic DAS login, and logout revocation.
- Keep actual Synoptikon mounting and real-browser equivalence as explicit
  remaining release gates; local typed Synoptikon composition is a surrogate.

## 0.92.0 - 2026-07-16

- Add fail-closed Axum router composition for Monas and Synoptikon host
  authentication and a ready-to-mount Monas DASObjectStore operational API.
- Consume Monas's real HttpOnly Prosopikon cookie in process, inject only the
  verified actor, deny missing/expired/logged-out sessions, and omit all
  intrinsic browser login/session issuer routes to prevent dual authority.
- Keep application mTLS/token endpoints outside the browser-cookie composer so
  service authentication remains an independent boundary.
- Require typed, structurally accepted and live-approved Synoptikon request
  context before its product router dispatches a protected handler.

## 0.91.0 - 2026-07-16

- Add concrete Monas/Prosopikon and Synoptikon session adapters that produce
  the verified GUI host-authentication context and drive protected routes.
- Reverify Monas sessions against the pinned store on every adaptation, hide
  the bearer behind an opaque SHA-256-derived identifier, cap request context
  lifetime at five minutes, and reject sessions immediately after logout.
- Require Synoptikon structural boundary validation plus a live entitlement/
  revocation verifier, and discard governance storage bindings before GUI
  extraction so host identity cannot grant DASObjectStore storage authority.

## 0.90.0 - 2026-07-16

- Add a strict versioned host-authenticated context for Monas standalone and
  Synoptikon-integrated Web hosting, with issuer/audience, bounded lifetime,
  CSRF binding, audit correlation, and live session/revocation verification.
- Make the GUI actor extractor accept only the verified host-context wrapper;
  raw host context, stale sessions, issuer mismatch, unknown fields, and an
  attempted storage-write grant fail closed.
- Keep daemon-owned storage authorization and the compatibility login intact
  while concrete host composition, migration, browser, and rollback evidence
  is completed before intrinsic authentication removal.

## 0.89.0 - 2026-07-16

- Add a same-commit remote-upload completion MVP acceptance through the real
  daemon handler and durable session, identity, capability, credential, and
  replay registries.
- Prove scoped one-time issuance, forged-capability rejection, provider
  verification before catalogue commit, idempotent exact replay, and safe retry
  after catalogue handoff failure without exposing renewal/provider secrets.
- Require the explicitly surrogate-labelled evidence for local release
  readiness; live Garage/shared-SQLite appliance execution remains blocked.

## 0.88.0 - 2026-07-16

- Add a same-commit application-auth MVP acceptance workflow through the real
  daemon authority, covering administrator service-principal registration,
  Ed25519 proof exchange, overlapping rotation, key and identity revocation,
  and redacted audit persistence.
- Prove mTLS certificate mappings are revalidated on every request and reject
  an established client immediately after daemon-owned certificate revocation.
- Require this secret-free security evidence in local release readiness while
  keeping production CA and appliance deployment acceptance explicit.

## 0.87.0 - 2026-07-16

- Add a same-commit product-profile MVP acceptance workflow covering real
  daemon provisioning and idempotent retry plus generated-data profile PUT,
  list, GET/range, verification, deletion, quota rejection, and restart.
- Allow an authenticated folder-profile ``Provision`` request to create its
  explicit missing leaf directory beneath an existing parent before canonical
  claim validation; drive/appliance roots and missing parent trees remain
  fail-closed.
- Require this non-secret product workflow evidence in the local release-
  readiness verifier while keeping physical DAS and x86_64 gates blocked.

## 0.86.0 - 2026-07-15

- Connect product-owned policy templates to an executable, idempotent daemon
  provisioning workflow shared by Synoptikon, Mneion, Mnemosyne, and
  standalone/package-managed adapters.
- Require explicit manifests, complete store/service policy, deployment roots,
  and authorization identity; reject contract drift before submission without
  deriving product defaults, paths, credentials, or provider endpoints.

## 0.85.0 - 2026-07-15

- Activate renewable capacity-reservation leases in the packaged daemon with
  the approved 60-minute lease and 10-minute maintenance cadence.
- Renew current-process and durable multipart authorities, retain unknown-age
  legacy reservations, reclaim only expired accounting without deleting
  payloads, and fail closed when durable journals cannot be enumerated.
- Persist a bounded atomic maintenance audit containing SHA-256 reservation
  digests rather than raw reservation IDs, object keys, or backend paths.

## 0.84.0 - 2026-07-15

- Generalize the canonical macOS local-Docker authority profile for named
  consumers and permit only the exact marker-protected Pinakotheke managed root
  below ``$HOME/.x-img/dasobjectstore``, while retaining private credentials
  below ``$HOME/.config/dasobjectstore`` and preserving AlleleAnchor defaults.

## 0.83.1 - 2026-07-15

- Restore the production Rust module-size release gate without exceptions by
  extracting daemon API validation adapters, request-handler error
  projections, and bounded-profile browser/S3/diagnostic dispatch into owned
  modules while preserving the existing transport and authorization behavior.

## 0.83.0 - 2026-07-15

- Expose registered folder-to-folder whole-store promotion through a strict,
  path-free, administrator-authorized daemon contract and supported
  ``store profile-migrate`` CLI workflow.
- Resolve backend bindings and capacity policy only inside the daemon, retain
  source placement, persist replay-safe checkpoints/provenance, commit the
  destination through shared catalogue authority, reconcile durable logical
  capacity, and publish the result in the common daemon job model.

## 0.82.0 - 2026-07-15

- Bridge verified whole-store folder-to-folder and folder-to-drive migration
  catalogues into shared live SQLite before reporting success.
- Reuse the stable migration ID across the crash journal and shared catalogue
  transaction so interrupted metadata commits retry exactly once while both
  the verified destination and source remain retained.

## 0.81.0 - 2026-07-15

- Move native application mTLS fingerprint mapping and per-request
  reauthorization behind a typed, path-free daemon Unix-socket contract; the
  Web process no longer reads daemon-owned identity or key registries.
- Persist redacted daemon-owned mTLS connection/request authorization and
  rejection audit events without collapsing same-second requests, including
  immediate post-revocation denial.
- Bind application identity, key, and audit paths to the daemon's configured
  state directory while accepting legacy Web registry-path configuration as
  ignored decode-only compatibility fields.

## 0.80.1 - 2026-07-15

- Revalidate application certificate mappings on every mTLS request so an
  existing HTTP keepalive or HTTP/2 connection immediately loses authority
  after certificate or identity revocation/expiry.
- Add a persistent-connection regression and correct the listener-audit status
  in the release backlog.

## 0.80.0 - 2026-07-15

- Add a dedicated production application mTLS listener with configured client
  CA verification and daemon-owned certificate-fingerprint mapping.
- Fail closed for missing, unknown, inactive, expired, or ambiguous client
  identities while allowing controlled same-identity certificate rotation.
- Remove application token and upload handoff routes from the ordinary HTTPS
  listener whenever mTLS is enabled, preventing bearer-only fallback.

## 0.79.0 - 2026-07-15

- Complete the application upload handoff with public capability-issuance and
  completion routes backed by EasyConnect renewal authentication, registered
  least-privilege application scope, CSPRNG single-use capabilities, durable
  exact-issuance validation, daemon-owned provider credentials, Garage HEAD
  verification, atomic catalogue publication, and idempotent retries.

## 0.78.0 - 2026-07-15

- Add authoritative Garage remote-upload completion: independent provider
  identity, size, and SHA-256 metadata verification now precedes an idempotent
  atomic shared-SQLite provider-placement commit and terminal job completion.
- Extend the strict EasyConnect upload contract with optional object-level
  completion metadata; paired single-file daemon uploads now stream SHA-256,
  attach provider metadata, and submit the contract automatically while
  retaining legacy directory-sync compatibility.

## 0.77.0 - 2026-07-15

- Complete the bounded provider-stream daemon data plane for authenticated
  PUT, GET/range, DELETE, and multipart operations with transactional quota,
  durable finalization, catalogue authority, backpressure, and cancellation.
- Add schema-versioned portable catalogue handoff, shared-SQLite transaction
  bridging, restart reconciliation, and whole-store migration provenance with
  explicit source-retirement authorization.
- Add native ARM64 Ubuntu and AlmaLinux package acceptance for install,
  reinstall, reboot, uninstall, systemd resource isolation, and bounded-folder
  provision/adopt/recovery using disposable Lima guests.
- Add a transactional macOS per-user launchd deployment adapter with
  ownership/symlink defenses, rejected-update rollback, and state-preserving
  uninstall.
- Add root-scoped Docker/Garage S3 acceptance with running-image revision
  verification and same-commit local deployment evidence reporting, while
  retaining explicit blockers for physical DAS and x86_64 acceptance.

## 0.76.27 - 2026-07-13

- Add the canonical runtime-to-transport projection for bounded profile-S3
  list pages, preserving the path-free response contract.

## 0.76.26 - 2026-07-13

- Add a versioned, path-free profile-S3 list transport contract with bounded
  request/response validation for future authenticated Web/S3 routing.

## 0.76.25 - 2026-07-13

- Make provider-neutral profile catalogue listings deterministic by sorting
  logical object IDs and versions before projection.

## 0.76.24 - 2026-07-13

- Reject duplicate managed-HDD telemetry marker identities before producing
  ambiguous per-disk IO samples.

## 0.76.23 - 2026-07-13

- Add bounded, catalogue-authoritative profile S3 list pages, verification,
  health, idempotent deletion, and daemon logical-capacity reconciliation.

## 0.76.22 - 2026-07-13

- Wire profile S3 PUT through the daemon-owned logical capacity admission
  provider before backend staging and catalogue commit.

## 0.76.21 - 2026-07-13

- Add a bounded provider-neutral profile range-read adapter for consumers that
  need resumable object access while preserving catalogue authority.

## 0.76.20 - 2026-07-13

- Add a provider-neutral profile S3 PUT adapter with known-length quota
  reservations, in-flight checksums, durable finalization, and catalogue
  commit semantics.

## 0.76.19 - 2026-07-13

- Add a provider-neutral profile S3 read adapter deriving list, HEAD, and GET
  from daemon-authoritative folder/drive catalogues.

## 0.76.18 - 2026-07-13

- Fail closed when an existing per-user service state directory is owned by a
  different user while preserving render-only first-run planning.

## 0.76.17 - 2026-07-13

- Expose bounded folder catalogue browsing through the daemon-owned CLI
  transport with redacted tabular and JSON output.

## 0.76.16 - 2026-07-13

- Add an authorized, profile-neutral folder catalogue browser transport that
  preserves logical identity and checksums without exposing backend paths.

## 0.76.15 - 2026-07-13

- Add core capacity-ledger regressions for contended admission, quota
  lowering, and deterministic reservation expiry.

## 0.76.14 - 2026-07-13

- Expose a side-effect-free CLI renderer for validated macOS per-user
  `launchd` service plans.

## 0.76.13 - 2026-07-13

- Add a macOS folder-profile fixture matrix for adoption, recovery, quota, and
  hostile-filesystem drift without Docker or DAS dependencies.

## 0.76.12 - 2026-07-13

- Add a validated, render-only macOS `launchd` user-service plan for per-user
  folder stores without performing host service mutations.

## 0.76.11 - 2026-07-13

- Add guarded drive-profile reconciliation planning and explicit adoption with
  restart-safe checkpoints while preserving source files.

## 0.76.10 - 2026-07-13

- Wire authenticated bounded-folder adoption through a daemon-owned,
  restart-safe reconciliation checkpoint with redacted adoption counts.

## 0.76.9 - 2026-07-13

- Expose redacted profile inspection through the typed CLI without leaking
  daemon-owned filesystem paths.

## 0.76.8 - 2026-07-13

- Add authenticated redacted profile inspection for folder drift and missing
  roots without exposing daemon-owned paths or recreating storage namespaces.

## 0.76.7 - 2026-07-13

- Require authenticated local administrator authorization for profile-binding
  mutations and keep daemon-owned backend paths out of consumer responses.

## 0.76.6 - 2026-07-13

- Preserve a daemon-internal persisted profile-binding read for diagnostics when
  a folder or drive root is missing, while capacity/backend reads remain
  canonicalized and fail closed.

## 0.76.5 - 2026-07-13

- Report daemon-derived unmanaged and unsafe folder-entry counts in profile
  create/adopt responses without exposing host paths or adopting user files.

## 0.76.4 - 2026-07-13

- Bootstrap bounded folder profile creation through the daemon's private
  namespace and durable empty catalogue without adopting unmanaged user files;
  catalogue snapshots are created with private Unix permissions.

## 0.76.3 - 2026-07-13

- Preflight profile-binding root and identity claims before initializing a
  capacity ledger, preventing rejected registrations from leaving orphaned
  durable capacity state.

## 0.76.2 - 2026-07-13

- Reject profile bindings that overlap another store's backend or staging root,
  and reject duplicate folder, drive, or appliance identities in the daemon
  registry while permitting an idempotent same-store replacement.

## 0.76.1 - 2026-07-13

- Fail closed when a non-dry-run profile binding has no daemon capacity
  provider for durable ledger initialization.

## 0.76.0 - 2026-07-13

- Publish an explicitly supplied daemon-local store definition only after
  profile binding validation and capacity-ledger initialization succeed.

## 0.75.0 - 2026-07-13

- Carry universal capacity policy through profile-binding registration and
  initialize the daemon ledger before binding persistence; bounded profiles now
  fail closed when no finite logical limit is supplied.

## 0.74.0 - 2026-07-13

- Add the `store profile-binding` CLI workflow for validated daemon-owned
  create/adopt binding registration from a portable manifest.

## 0.73.0 - 2026-07-13

- Add daemon-owned profile binding create/adopt registration transport with
  typed manifest/root validation and atomic registry persistence.

## 0.72.120 - 2026-07-13

- Add explicit fail-closed profile-binding admission mode while preserving
  legacy/appliance probe fallback until profile bootstrap is available.

## 0.72.119 - 2026-07-13

- Add a state-scoped profile-binding registry path helper with an explicit
  environment override, keeping daemon and container deployments consistent.

## 0.72.118 - 2026-07-13

- Reject system-root profile bindings so daemon capacity probes cannot accept
  an unbounded host filesystem as a folder or drive backend.

## 0.72.117 - 2026-07-13

- Harden profile-binding registry compatibility with strict field decoding,
  duplicate-store rejection, and collision-safe atomic writer temporary files.

## 0.72.116 - 2026-07-13

- Add daemon-owned profile bindings that validate portable manifests, resolve
  canonical folder/drive roots, and feed per-store capacity probes without
  exposing host paths through consumer-facing store definitions.

## 0.72.115 - 2026-07-13

- Initialize daemon-owned capacity ledgers before publishing newly-created
  ObjectStores, keeping bounded stores restart-safe and immediately admitting
  only through durable quota state.

## 0.72.114 - 2026-07-13

- Encode the approved storage-authority and consumer-boundary decisions and
  add a bounded macOS validation-root mode to the local Docker profile.

## 0.72.113 - 2026-07-13

- Refresh Web screenshot fixtures for the v1 health contract, home telemetry,
  users-first Local Access readiness, and ObjectStore enclosure inventory;
  await asynchronous task-pane closure in the runner before asserting hidden
  state.

## 0.72.112 - 2026-07-13

- Release remote-upload capacity reservations when daemon job/progress setup
  fails before transfer execution.

## 0.72.111 - 2026-07-13

- Add focused Web source/component contracts for Mnemosyne footer mounting,
  TaskPane keyboard/focus boundaries, Local Access, endpoint editing, and
  target-scoped Remote Upload gating.

## 0.72.110 - 2026-07-13

- Add guarded drive migration/reopen coverage for authoritative catalogue
  records and logical usage restoration.

## 0.72.109 - 2026-07-13

- Strengthen migration reopen coverage to assert authoritative logical usage is
  restored alongside destination catalogue records.

## 0.72.108 - 2026-07-13

- Move enclosure wizard selectors into feature-owned CSS with base-leakage and
  registration-order regression coverage.

## 0.72.107 - 2026-07-13

- Centralize checked logical used-byte accounting through the shared catalogue
  authority contract for folder-profile initialization.
- Route folder adoption catalogue commits through the shared authority seam.
- Commit verified migration destinations through the authority before advancing
  migration state, with destination-reopen coverage.
- Mark the published profile/host-mode support matrix and fail-closed upgrade
  policy as delivered while retaining appliance and product-adapter blocks.
- Move Activity report dropzone/progress styles into a feature-owned CSS sheet
  with order and base-leakage regression coverage.

## 0.72.106 - 2026-07-13

## 0.72.105 - 2026-07-13

## 0.72.104 - 2026-07-13

## 0.72.103 - 2026-07-13

## 0.72.102 - 2026-07-13

- Adapt the SSD-backed drive profile to the shared catalogue authority and
  fail closed on drive-guard loss for catalogue reads and mutations.

## 0.72.101 - 2026-07-13

- Add all-or-none authority-batch regression coverage across conflicting
  versions and catalogue restart.

## 0.72.100 - 2026-07-13

- Add the profile-neutral `ObjectCatalogueAuthority` batch contract and adapt
  the durable folder catalogue without changing portable manifest v1.

## 0.72.99 - 2026-07-13

- Add a direct `Back to ObjectStores` action to the target-required Remote
  Upload state, keeping the scoped workflow navigable without an unscoped form.

## 0.72.98 - 2026-07-13

- Keep guarded direct-to-HDD imports on the one-read inline-checksum path;
  trusted expected digests are now optional post-copy verification rather than
  an unconditional pre-copy source hash.

## 0.72.97 - 2026-07-13

- Require an explicit ObjectStore target at the Remote Upload page boundary,
  percent-encode target IDs in the workspace route, and render a clear
  target-required state instead of mounting an unscoped dropzone.

## 0.72.96 - 2026-07-13

- Correct the capacity-gate status to reflect the delivered TUI and
  authenticated bounded Web bridge, while retaining open external adapter and
  multipart/catalogue work.
- Prove authenticated Web cancellation retains its reserved priority bridge
  while routine administrator capacity is saturated.
- Prove the daemon-backed Web object browser fails fast with a typed 429 before
  invoking its client when the routine bridge is saturated.
- Add the strict, profile-neutral ``portable_object_catalogue.v1`` companion
  contract for object versions, provenance, lifecycle/protection, and folder,
  drive, appliance, or provider placements without changing manifest v1.
- Add a focused Remote Upload source contract proving the dropzone stays hidden
  until an explicit writable target is authorized and no first-store fallback
  can silently select a destination.

## 0.72.92 - 2026-07-13

- Add deterministic static-asset permit saturation coverage proving the
  bounded Web lane fails fast and recovers, and prove standalone local login
  remains available while an unrelated daemon bridge worker is blocked.

## 0.72.91 - 2026-07-13

- Extend the local bridge-saturation regression to prove both daemon-independent
  health and liveness remain responsive while a daemon worker is blocked.

## 0.72.90 - 2026-07-13

- Add a fail-closed drive capacity view that rejects stale or unavailable SSD
  identity guards before presenting live capacity.

## 0.72.89 - 2026-07-13

- Reuse the bounded, profile-neutral folder catalogue browser projection
  through the dedicated SSD drive guard without exposing payload or invented
  appliance placement metadata.

## 0.72.88 - 2026-07-13

- Add a bounded, profile-neutral folder catalogue browser projection that
  preserves authoritative keys, versions, sizes, checksums, and locations
  without inventing appliance-only placement metadata.

## 0.72.87 - 2026-07-13

- Add a compact ``ingest control --tui`` acknowledgement with typed state,
  preview warnings, and parser/renderer regression coverage.

## 0.72.86 - 2026-07-13

- Document operator triage for SSD/HDD ingest pressure and safe daemon control
  actions, including escalation evidence and blocked soak boundaries.

## 0.72.85 - 2026-07-13

- Add a deterministic bridge-saturation regression proving daemon-independent
  liveness remains responsive while a daemon worker is blocked.

## 0.72.84 - 2026-07-13

- Add authenticated Web admin pause/throttle/resume routing and typed client
  contracts for daemon file ingest control.

## 0.72.83 - 2026-07-13

- Add daemon-owned and CLI emergency file-ingest pause/throttle/resume control
  with confirmation, dry-run preview, and safe between-object admission.

## 0.72.82 - 2026-07-13

- Add the typed Web client getter and encoded path helper for authenticated
  store-scoped live capacity status.

## 0.72.81 - 2026-07-13

- Add an authenticated store-scoped Web capacity-status route through the
  bounded daemon bridge with typed saturation, degradation, and deadline
  failures.

## 0.72.80 - 2026-07-13

- Load the daemon ingest resource policy from the packaged runtime config and
  inject it into local file-ingest reservations, preserving safe defaults for
  legacy config files.

## 0.72.79 - 2026-07-13

- Route normal CLI `store create` requests with a writer group through the
  typed daemon object-store creation contract when the packaged daemon is
  available, while retaining explicit registry and adoption paths for
  migration tooling.

## 0.72.78 - 2026-07-13

- Wire local file ingest through the shared bounded daemon resource gate before
  source enumeration, with automatic release on completion or failure.

## 0.72.77 - 2026-07-13

- Add the typed Web client contract and path helper for the authenticated
  cached dashboard status endpoint.

## 0.72.76 - 2026-07-13

- Show the daemon ingest admission action, limiting reason, and worker schedule
  in the live TUI when that control-plane snapshot is available.

## 0.72.75 - 2026-07-13

- Add a transactional daemon ingest resource gate for CPU, memory, socket
  workers, and I/O workers with automatic lease release.

## 0.72.74 - 2026-07-13

- Add a daemon ingest admission contract combining source-read backpressure and
  adaptive worker scheduling into typed run/throttle/block decisions.

## 0.72.73 - 2026-07-13

- Add an authenticated cached dashboard status contract with explicit
  cold-start failure and stale-last-success semantics, and document the
  additive endpoint for operators and integrations.

## 0.72.72 - 2026-07-13

- Bound standalone Web static-asset reads behind a small async semaphore and
  apply explicit no-cache or immutable fingerprinted-asset cache headers.

## 0.72.71 - 2026-07-13

- Correct the CSS campaign ledger to distinguish completed feature-style
  extraction from the still environment-gated screenshot artifacts.

## 0.72.70 - 2026-07-13

- Move enclosure inventory, drive detail, and responsive layout rules into a
  feature-owned Web stylesheet with load-order and leakage tests.

## 0.72.69 - 2026-07-13

- Move authentication shell and login form styles into a feature-owned Web
  stylesheet while retaining shared primitives in the base sheet.

## 0.72.68 - 2026-07-13

- Add a macOS full-filesystem capacity-provider fixture using real ``statvfs``
  observations and transactional reservation settlement.

## 0.72.67 - 2026-07-13

- Verify typed multipart-style remote transfer adapters use daemon capacity
  admission, commit reservations after success, and release on rejection.

## 0.72.66 - 2026-07-13

- Add an optional Web ObjectStore capacity-status contract with explicit
  unavailable fallback while authenticated daemon-provider wiring is pending.

## 0.72.65 - 2026-07-13

- Render daemon-owned ObjectStore capacity snapshots in the TUI, including
  logical reservations, backend/SSD availability, amplification, thresholds,
  and admission blocking reasons.

## 0.72.64 - 2026-07-13

- Update screenshot fixtures and workflow assertions for users-first Local
  Access and endpoint inventory/task panes.

## 0.72.63 - 2026-07-13

- Refactor Endpoints into an inventory-first table with contextual add/edit
  task panes and live-update review gating.

## 0.72.62 - 2026-07-13

- Make Local Access users-first with per-user qualification/group authority,
  an Add-user task pane, secondary group management, and responsive styles.

## 0.72.61 - 2026-07-13

- Show target-scoped remote-upload title, writer/capacity context, and paired
  agent ingress policy before file selection.

## 0.72.60 - 2026-07-13

- Add writable ObjectStore upload actions that carry the selected target into
  the target-scoped remote-upload pane.

## 0.72.59 - 2026-07-13

- Remove the unscoped Remote Upload workspace from primary navigation while
  target-scoped ObjectStore upload entry is completed.

## 0.72.58 - 2026-07-13

- Add read-only daemon and CLI capacity status with ledger pressure,
  reservation, backend/SSD availability, and explicit admission-block reasons.

## 0.72.57 - 2026-07-13

- Add an operator runbook for restoring Home telemetry, distinguishing warm-up,
  missing-device diagnostics, idle samples, and stale service state.

## 0.72.56 - 2026-07-13

- Add fixture coverage for SATA, partition, USB alias, device-mapper alias,
  warm-up, non-zero rates, and missing-device telemetry diagnostics.

## 0.72.55 - 2026-07-13

- Add a route-level availability regression proving liveness remains healthy
  while daemon-backed Activity degrades with typed warnings.

## 0.72.54 - 2026-07-13

- Preserve the last successful Home dashboard snapshot across failed refreshes
  with explicit stale-data and retry guidance.

## 0.72.53 - 2026-07-13

- Consolidate Web table and reusable-widget styling into shared responsive
  primitives with semantic source contracts and safe task-pane form handling.

## 0.72.52 - 2026-07-13

- Keep bounded-folder catalogue visibility and logical usage coherent after
  verified removal; catalogue failure leaves the payload and accounting
  untouched, while payload failure restores the catalogue record.

## 0.72.51 - 2026-07-13

- Restore bounded-folder logical usage from the durable catalogue on reopen and
  reject mismatched caller accounting before filesystem access.

## 0.72.50 - 2026-07-13

- Harden folder catalogue recovery with unique temporary names and fail-closed
  malformed/schema/identity/conflict regression tests.

## 0.72.49 - 2026-07-12

- Correct Web screenshot regression validation for the approved sans-serif
  Mnemosyne footer contract.

## 0.72.48 - 2026-07-12

- Add the shared Yew TaskPane primitive with explicit workflow modes,
  focus/escape behavior, labelled forms, and responsive side-sheet styling.

## 0.72.47 - 2026-07-12

- Add shared Web semantic interaction and status tokens with regression
  coverage, keeping Mnemosyne green reserved for provenance/footer surfaces.

## 0.72.46 - 2026-07-12

- Add explicit bounded-folder adoption execution with stable-source checks,
  durable finalization, capacity settlement, restart-safe checkpoints, and a
  private idempotent folder catalogue snapshot.

## 0.72.45 - 2026-07-12

- Add durable capacity-reservation timestamps, schema-v1 compatibility, and a
  caller-scheduled stale-reservation expiry sweep with rollback-safe provider
  persistence.

## 0.72.44 - 2026-07-12

- Deliver the Mnemosyne footer contract with local wordmark/partial assets,
  green provenance surface, responsive flex-shell layout, and regression tests.

## 0.72.43 - 2026-07-12

- Reject capacity-enabled local-ingest copy overrides that differ from the
  daemon ObjectStore policy before source reads begin.

## 0.72.42 - 2026-07-12

- Pass daemon-owned capacity reservations through Garage S3 reconciliation
  into the local ingest settlement lifecycle.

## 0.72.41 - 2026-07-12

- Wire local file ingest to daemon-owned per-object capacity reservations with
  verified ingress-origin admission and commit/release cleanup.

## 0.72.40 - 2026-07-12

- Wire remote S3 transfer jobs to daemon-owned capacity reservations, committing
  or releasing each job reservation across transfer and catalogue outcomes.

## 0.72.39 - 2026-07-12

- Add durable capacity-reservation commit and release operations with
  snapshot rollback when persistence fails.

## 0.72.38 - 2026-07-12

- Import the approved Mnemosyne partial branding asset as a local Trunk file
  with pinned SHA-256 provenance coverage.

## 0.72.37 - 2026-07-12

- Install a daemon-owned registry-backed capacity provider with persisted
  reservations and backend/SSD filesystem probes; bounded stores fail closed
  until their ledger is initialized, and daemon policy owns the copy count.

## 0.72.36 - 2026-07-12

- Expose an authenticated, read-only capacity-admission daemon route with
  typed client plumbing and fail-closed unavailable-provider errors.

## 0.72.35 - 2026-07-12

- Add read-only CLI profile-capability discovery with human and JSON output.

## 0.72.34 - 2026-07-12

- Move Activity workspace grids, queues, and task cards into a feature-owned
  responsive stylesheet with CSS ownership and order tests.

## 0.72.33 - 2026-07-12

- Move Object Browser CSS into a feature-owned responsive stylesheet with
  contract coverage while preserving shared status-pill styling.

## 0.72.32 - 2026-07-12

- Preserve safe provider reconciliation resumes by carrying stable S3 ETags as
  source revisions when listings provide them.

## 0.72.31 - 2026-07-12

- Make folder reconciliation checkpoints revision-aware so changed or legacy
  revision-less sources cannot be skipped or resumed as authoritative.

## 0.72.30 - 2026-07-12

- Add daemon atomic, fsync-ordered capacity-ledger JSON persistence with
  corrupt-state and future-schema rejection.

## 0.72.29 - 2026-07-12

- Add strict schema-versioned capacity-ledger snapshot and restore contracts
  for restart-safe reservation persistence.

## 0.72.28 - 2026-07-12

- Expose static folder/drive/appliance capability discovery through the typed
  daemon request, response, and client boundaries.

## 0.72.27 - 2026-07-12

- Add a read-only folder inspection bridge that emits resumable reconciliation
  manifest entries without adopting user files or unsafe paths.

## 0.72.26 - 2026-07-12

- Gate remote-upload completion on a daemon-owned manifest/catalogue handoff,
  preserving failed state and permit release when that handoff rejects.

## 0.72.25 - 2026-07-12

- Extend the migration worker to guarded dedicated-SSD drive destinations
  while retaining source data through verification and retirement approval.

## 0.72.24 - 2026-07-12

- Add a daemon folder-to-folder migration worker with source verification,
  bounded destination admission, durable finalization, and retirement-pending
  safety semantics.

## 0.72.23 - 2026-07-12

- Add a strict Mnemosyne adapter envelope for product-owned storage-policy
  templates without embedding defaults or provisioning behavior.

## 0.72.22 - 2026-07-12

- Add concurrent capacity-reservation regression coverage proving the
  transactional ledger cannot overbook a bounded logical quota.

## 0.72.21 - 2026-07-12

- Add an atomic daemon capacity evaluate-and-reserve helper keyed by client
  request ID, preserving unchanged ledgers for rejected requests.

## 0.72.20 - 2026-07-12

- Extend capacity admission decisions with backend free space, policy
  thresholds, and copy-amplification observations for presentation adapters.

## 0.72.19 - 2026-07-12

- Add a daemon capacity-admission helper that reads logical usage and
  outstanding reservations from the live reservation ledger.

## 0.72.18 - 2026-07-12

- Add atomic parent/child SubObject capacity reservations and commits while
  preserving the standalone store ledger contract.

## 0.72.17 - 2026-07-12

- Add a typed logical object-version capacity charge so deduplicated versions
  are still accounted at full logical size before physical placement.

## 0.72.16 - 2026-07-12

- Align Debian package-asset regression expectations with the authoritative
  dependency contract, restoring a green workspace test baseline.
- Synchronize the checked-in product manifest version with the workspace
  release version.

## 0.72.15 - 2026-07-12

- Add a shared, bounded `StoragePolicyTemplate` contract for product-owned
  profile requests, including typed ingress and local-copy validation without
  hardcoding product defaults or provisioning behavior.

## 0.72.14 - 2026-07-12

- Mark migration source-retention execution as partial: core state/checkpoints
  are delivered while daemon copy/catalogue workers remain open.

## 0.72.13 - 2026-07-12

- Reconcile TODO campaign gate markers so partial delivery and external
  blockers are visible alongside completed sub-slices.

## 0.72.12 - 2026-07-12

- Publish the profile-by-host-mode support matrix and fail-closed migration
  policy for local preview and DASServer-blocked paths.

## 0.72.11 - 2026-07-12

- Add atomic schema-versioned migration checkpoint save/load with strict
  source-retention invariants.

## 0.72.10 - 2026-07-12

- Add deterministic folder source-mutation regression coverage for stable-file
  validation before adoption.

## 0.72.9 - 2026-07-12

- Add a resumable profile-promotion state machine that retains source
  placement until verification and explicit retirement confirmation.

## 0.72.8 - 2026-07-12

- Derive capacity SSD-staging requirements from typed ingress origins rather
  than caller-supplied booleans.

## 0.72.7 - 2026-07-12

- Make SSD staging an explicit capacity-admission input so approved direct
  ingress bypasses only the SSD-free constraint.

## 0.72.6 - 2026-07-12

- Harden folder private namespace permissions to owner-only directories and
  payload files without changing user-selected roots.

## 0.72.5 - 2026-07-12

- Declare static local failure-domain ceilings in profile capability discovery,
  without implying current placement or external replication.

## 0.72.4 - 2026-07-12

- Add a versioned static profile-capability catalogue for product adapters,
  separating backend operations from service requirements and runtime health.

## 0.72.3 - 2026-07-12

- Add pure per-user/system folder host-path derivation with explicit missing
  runtime handling and bounded socket-path validation.

## 0.72.2 - 2026-07-12

- Add strict v1 ObjectStore manifest decoding with fail-closed future-schema
  handling and dedicated compatibility/migration documentation.

## 0.72.1 - 2026-07-12

- Document manifest compatibility and migration rules and add a future-schema
  rejection regression test.

## 0.72.0 - 2026-07-12

- Expose guarded drive-profile capacity snapshots and read-only user-tree
  inspection through the dedicated SSD backend boundary.

## 0.71.99 - 2026-07-12

- Add a guarded drive backend that reuses hardened folder storage semantics
  while failing closed on injected mount or identity drift.

## 0.71.98 - 2026-07-12

- Add injected SSD drive-profile validation for stable identities, safe mounts,
  root exclusion, and writable media checks without probing hardware.

## 0.71.97 - 2026-07-12

- Require folder staged byte counts to match capacity reservations before
  commit, preventing usage-accounting drift.

## 0.71.96 - 2026-07-12

- Add checked used-byte debits for stable folder deletion with underflow
  protection and capacity recovery.

## 0.71.95 - 2026-07-12

- Add derived capacity pressure states and non-destructive quota-policy updates
  that preserve existing usage while rejecting new over-quota reservations.

## 0.71.94 - 2026-07-12

- Add transport-neutral daemon capacity admission request and decision
  contracts with stable rejection reasons and optional direct-ingress SSD
  observations.

## 0.71.93 - 2026-07-12

- Validate folder object fd/path identity and stable size while hashing, and
  keep staged reservations recoverable when finalization detects tampering.

## 0.71.92 - 2026-07-12

- Reject hard-linked folder import sources and classify hard-linked user files
  as unsafe; add stable-source staging that rechecks content after copying.

## 0.71.91 - 2026-07-12

- Keep folder-backend enumeration locations aligned with finalized catalogue
  locations while preserving nested user-visible object hierarchy.

## 0.71.90 - 2026-07-12

- Add strictest-constraint capacity admission evaluation across logical quota,
  backend reserve, SSD staging, and copy amplification.

## 0.71.89 - 2026-07-12

- Record the current DASServer/Garage access and unresolved public-auth/profile
  decisions in TODO so automation can skip repeated blockers and drain local
  work safely.

## 0.71.88 - 2026-07-12

- Reject drive manifests without stable device identity or with a system-root
  mount hint, preserving explicit SSD/profile safety boundaries.

## 0.71.87 - 2026-07-12

- Require explicit non-rotational SSD media classification in drive manifests,
  alongside stable filesystem and device identities.

## 0.71.86 - 2026-07-12

- Expose typed folder capacity snapshots alongside browse, read, verify, and
  health operations for profile-aware admission inspection.

## 0.71.85 - 2026-07-12

- Add read-only folder hierarchy inspection that reports unmanaged and unsafe
  entries without silently adopting user files.

## 0.71.84 - 2026-07-12

- Harden folder backend namespace and parent traversal against symlink escapes
  and reject non-regular filesystem entries during enumeration.

## 0.71.83 - 2026-07-12

- Require finite logical capacity when opening a folder backend, preventing
  unbounded new folder stores while preserving legacy appliance defaults.

## 0.71.82 - 2026-07-12

- Add a bounded folder backend that hashes in flight, fsyncs and atomically
  finalizes same-filesystem files, and exposes safe read/verify/enumerate/remove
  operations through the shared backend contract.

## 0.71.81 - 2026-07-12

- Move Home telemetry chart styling into a feature-owned CSS sheet while
  retaining shared global primitives and CSS contract coverage.

## 0.71.80 - 2026-07-12

- Close the GUI authentication route decomposition milestone after verifying
  dedicated router, contract, client, identity, validation, parsing, reporting,
  local-group, and enclosure modules with the size guard.

## 0.71.79 - 2026-07-12

- Add the shared capability-based `ObjectStoreBackend` contract and typed
  backend records for validation, reservation, staging, durable finalization,
  reads, enumeration, verification, health, reconciliation, and removal.

## 0.71.78 - 2026-07-12

- Add profile-independent protection policy names to portable ObjectStore
  manifests for local-only, reproducible, external, and appliance protection.

## 0.71.77 - 2026-07-12

- Add a versioned portable ObjectStore manifest with explicit folder, drive,
  and appliance backend references while preserving legacy metadata semantics.

## 0.71.76 - 2026-07-12

- Add validated logical-capacity policy fields and a transactional core
  reservation ledger while retaining legacy unbounded policy defaults for
  compatibility during profile rollout.

## 0.71.75 - 2026-07-12

- Add compatibility-sensitive `DeploymentProfile` and orthogonal `HostMode`
  domain vocabulary for folder, drive, and appliance rollout contracts.

## 0.71.74 - 2026-07-12

- Add a daemon-independent `/api/v1/liveness` readiness contract for Web
  health checks without changing authenticated dashboard dependencies.

## 0.71.73 - 2026-07-12

- Preserve invalid Home throughput samples as fixed-position gaps and split the
  SVG chart into non-interpolating segments with an explicit gap diagnostic.

## 0.71.72 - 2026-07-12

- Make Home throughput provenance visible with source badges and distinct line
  treatments for daemon telemetry, legacy fallback, fixtures, and unavailable
  data while retaining diagnostics for follow-up gap handling.

## 0.71.71 - 2026-07-12

- Bound idle GUI daemon socket calls with progress-aware cancellation so a
  stalled bridge worker releases its capacity without changing CLI or
  long-running ingest transport behavior.

## 0.71.70 - 2026-07-12

- Label Home throughput summaries by daemon telemetry, legacy file fallback, or
  unavailable state and preserve diagnostics through the Web response contract.

## 0.71.69 - 2026-07-12

- Carry Home Disk IO collection quality and raw missing-data markers alongside
  the per-disk diagnostics, with optional fields for legacy clients.

## 0.71.68 - 2026-07-12

- Add per-disk Home Disk IO rows with mapped identity, rates, missing reasons,
  and deterministic sample age while preserving aggregate totals and legacy
  response decoding.

## 0.71.67 - 2026-07-12

- Propagate mapped disk identity, missing reasons, and sample timestamps through
  daemon disk-IO summaries and surface warm-up/missing-device diagnostics in the
  Home Disk IO card without discarding valid disk totals.

## 0.71.66 - 2026-07-12

- Resolve managed-HDD telemetry markers through fixtureable sysfs and stable
  device aliases before reporting missing `/proc/diskstats` mappings.

## 0.71.65 - 2026-07-12

- Distinguish first-sample disk-IO warm-up from daemon-startup or unavailable
  telemetry so operators do not mistake an expected initial gap for an idle or
  failed disk.

## 0.71.64 - 2026-07-12

- Harden the Web daemon bridge circuit state against stale completions and
  classify object-browser transport failures separately from daemon validation
  errors while retaining single-probe recovery.

## 0.71.63 - 2026-07-12

- Keep Web administrator cancellation on an independent bounded daemon bridge
  so routine circuit degradation cannot suppress emergency cancellation.

## 0.71.62 - 2026-07-12

- Bound Web performance-report PDF rebuilds to a dedicated two-worker blocking
  lane with typed overload responses so report rendering cannot exhaust Axum
  or daemon bridge capacity.

## 0.71.61 - 2026-07-12

- Add single-probe half-open semantics to the daemon bridge circuit breaker so
  cooldown recovery cannot stampede a stalled daemon.

## 0.71.60 - 2026-07-12

- Add a bounded best-effort daemon bridge circuit breaker: repeated transport
  deadlines/worker failures produce typed degraded responses until cooldown,
  without tripping on normal request errors or capacity saturation.

## 0.71.59 - 2026-07-12

- Route Web local-group creation and membership assignment through the bounded
  daemon bridge while preserving post-acceptance registry updates.

## 0.71.58 - 2026-07-12

- Route Web enclosure-preparation submissions through the bounded daemon bridge
  while preserving daemon-owned destructive-operation safety gates.

## 0.71.57 - 2026-07-12

- Route Web ObjectStore ingest-policy updates through the bounded daemon bridge
  while preserving daemon-owned validation and direct-HDD confirmation gates.

## 0.71.56 - 2026-07-12

- Route Web endpoint-inventory upsert through the bounded daemon bridge while
  preserving daemon-owned validation and typed overload/deadline failures.

## 0.71.55 - 2026-07-12

- Route Web ObjectStore creation through the bounded daemon bridge while
  preserving daemon-owned mutation and typed overload/deadline failures.

## 0.71.54 - 2026-07-12

- Route Web administrator job status and cancellation through the bounded
  daemon bridge, preserving typed overload/deadline responses and cancellation
  priority across the Web and daemon boundaries.

## 0.71.53 - 2026-07-12

- Route standalone remote-authentication pairing, approval, and exchange
  through the bounded daemon bridge with typed busy/deadline failures.

## 0.71.52 - 2026-07-12

- Route the Activity workspace daemon job-list lookup through the shared
  bounded bridge while preserving a degraded 200 response with actionable
  warnings when daemon capacity or deadlines prevent a live snapshot.

## 0.71.51 - 2026-07-12

- Bound folder archive generation to two concurrent blocking workers, retaining
  archive permits until tar streams finish and returning typed overload errors
  when archive capacity is saturated.

## 0.71.50 - 2026-07-12

- Route ObjectStore file and folder download lookups through the bounded GUI
  daemon bridge, preserving typed overload/deadline responses and releasing
  control capacity before payload streaming.

## 0.71.49 - 2026-07-12

- Rebaseline historical TODO/roadmap claims around reconciliation, module-size
  exceptions, and control-plane capacity; document the current Garage
  checkpoint/cancellation limits and the remaining appliance/byte-range gaps.

## 0.71.48 - 2026-07-12

- Add the first bounded async GUI-to-daemon bridge for ObjectStore browser
  listings: synchronous socket work runs on a capped blocking pool, has a
  typed overload response, and is subject to an overall deadline.

## 0.71.47 - 2026-07-12

- Reserve a bounded Unix-socket priority lane for administrator cancellation
  requests so routine control queries and ingest submissions cannot exhaust the
  cancellation capacity; saturated lanes return the typed `server_busy` error.

## 0.71.46 - 2026-07-12

- Add administrator cancellation tokens to active Garage reconciliation jobs;
  cancellation is checked between provider transfers while durable in-progress
  manifests remain available for restart.

## 0.71.45 - 2026-07-12

- Wire durable reconciliation manifests into Garage S3 reconciliation:
  enumerate keys safely, reject malformed/colliding paths before transfer,
  download per key with atomic checkpoints, and stream per-key progress through
  the daemon job path.

## 0.71.44 - 2026-07-12

- Correct the roadmap baseline to record that the production module-size guard
  passes without exceptions and that reconciliation now has a durable manifest
  foundation while provider transfer integration remains open.

## 0.71.43 - 2026-07-12

- Add a versioned provider-independent reconciliation manifest/resume planner
  with safe key normalization, collision and malformed-key reporting, atomic
  durable checkpoints, and restart coverage; Garage worker integration remains
  a follow-up.

## 0.71.42 - 2026-07-12

- Route `disk prepare-das` through the daemon-owned enclosure executor and
  remove destructive preparation writes from the normal CLI path; preserve
  dry-run command plans and action-time safety gates.

## 0.71.41 - 2026-07-12

- Add the daemon-owned enclosure preparation executor with typed validation,
  command-runner injection, ext4/xfs planning, and atomic fsync'd role
  markers; CLI routing remains a separate follow-up.

## 0.71.40 - 2026-07-12

- Split the Web API administration request/response contracts into a focused
  module so all production modules pass the enforced size guard without
  exceptions.

## 0.71.39 - 2026-07-12

- Split shared Web API request/response contracts into a dedicated module,
  preserving wasm/test decoding and removing the final Web API size exception.

## 0.71.38 - 2026-07-12

- Split GUI API product workspace view models and bootstrap projections into a
  focused module, preserving public JSON types and route contracts.

## 0.71.37 - 2026-07-12

- Extract GUI administrator request validation, managed-mount rejection,
  client-request-ID checks, and action-specific confirmation markers into a
  focused validation module while preserving dry-run safety gates and errors.

## 0.71.36 - 2026-07-12

- Extract GUI standalone authentication, session, remote-authentication, and
  EasyConnect handlers into a focused identity-routes module; preserve router
  visibility and local-password error contracts.

## 0.71.35 - 2026-07-12

- Extract GUI API local-user authority, local-group, and enclosure daemon
  client adapters into a focused authentication-admin module while preserving
  request/error projections and route behavior.

## 0.71.34 - 2026-07-12

- Remove stale daemon and GUI module-size exception entries after guard
  validation; the reviewed baseline now lists only the three active GUI
  exceptions.

## 0.71.33 - 2026-07-12

- Move Object export/put disk-root mapping validation beside its command
  handlers and add malformed-ID, empty-path, and order-preservation tests.

## 0.71.32 - 2026-07-12

- Extract shared live-SQLite path resolution into the CLI metadata-path module
  while preserving explicit override behavior and unknown-store diagnostics.

## 0.71.31 - 2026-07-12

- Extract ingest queue inspection, rendering, and daemon-owned drain handling
  into a focused CLI module while preserving dry-run risk gates and output
  contracts.

## 0.71.30 - 2026-07-12

- Extract the hidden local-direct ingest fallback into a focused CLI module and
  remove the CLI runner's temporary module-size exception; preserve source
  collection, placement, authorization, and progress contracts.

## 0.71.29 - 2026-07-12

- Extract portable registry mirroring, known-root validation, and writer-group
  registry/ACL access into the CLI registry-access module while preserving
  fail-closed Linux group checks and non-Linux no-op behavior.

## 0.71.28 - 2026-07-12

- Extract host connection-status assessment, probe projection, preferred-path
  selection, and operator recommendations into the CLI connection module while
  preserving Thunderbolt preference and USB fallback guidance.

## 0.71.27 - 2026-07-12

- Move platform health collection, disk scoring, and OS-specific adapters into
  the CLI health module while preserving output contracts.

## 0.71.26 - 2026-07-12

- Extract managed-DAS roots, marker validation, supported-enclosure checks, and
  SSD/HDD root policy into a focused CLI module.

## 0.71.25 - 2026-07-12

- Extract packaged-daemon source canonicalization and Linux ACL planning into
  a focused ingest source-access module with fail-closed errors.

## 0.71.24 - 2026-07-12

- Extract daemon-backed ingest request submission, builders, TUI streaming, and
  completion rendering into a focused CLI module.

## 0.71.23 - 2026-07-12

- Mark the CLI performance execution-engine decomposition complete; remaining
  runner size work is now isolated to platform and ingest command families.

## 0.71.22 - 2026-07-12

- Extract performance-test lifecycle setup, provenance, scenario execution,
  and report assembly into a focused run module.

## 0.71.21 - 2026-07-12

- Move performance report persistence and QR/PDF/metadata helpers into the
  report module while preserving artifact and authoritative-policy contracts.

## 0.71.20 - 2026-07-12

- Extract performance scenario-matrix execution orchestration into a focused
  module while preserving ordering, result aggregation, and TUI context.

## 0.71.19 - 2026-07-12

- Extract the direct-HDD performance scenario into a focused module while
  preserving bounded placement, split timing, and live TUI accounting.

## 0.71.18 - 2026-07-12

- Extract the overlapping SSD pipeline performance scenario into a focused
  module while preserving bounded residency admission and HDD-drain overlap.

## 0.71.17 - 2026-07-12

- Extract the SSD stage-then-drain performance scenario into a focused module,
  preserving bounded HDD fan-out, source-read accounting, and batch ordering.

## 0.71.16 - 2026-07-12

- Extract the SSD-only performance scenario into a focused execution module,
  preserving bounded residency batches and SSD write/readback telemetry.

## 0.71.15 - 2026-07-12

- Extract shared CLI performance job, queue, and active HDD-write state into a
  focused execution module while preserving FIFO backpressure and telemetry.

## 0.71.14 - 2026-07-12

- Extract CLI performance disk placement and bounded queue-capacity scheduling
  into a focused module while preserving distinct-disk redundancy behavior.

## 0.71.6 - 2026-07-12

- Extract CLI performance live-rate accounting into a dedicated module with
  focused coverage for idle gaps and HDD-only sync time.
- Refresh the store-contents tree regression assertions to match its explicit
  file/directory labels.

## 0.71.7 - 2026-07-12

- Extract bounded asynchronous SSD settlement and queue-drain completion into a
  dedicated CLI performance module with multi-job regression coverage.

## 0.71.8 - 2026-07-12

- Split daemon storage reconciliation and registry/path helpers into focused
  request-handler modules; the production module-size guard now passes against
  the reviewed baseline.

## 0.71.9 - 2026-07-12

- Split request-handler orchestration, job projection, and shared request
  helpers so the daemon request-handler façade is within the production module
  budget without changing typed response or error contracts.

## 0.71.10 - 2026-07-12

- Extract daemon ingest pipeline work records and live progress/rate state into
  a focused module while preserving SSD-first/direct-HDD and telemetry tests.

## 0.71.11 - 2026-07-12

- Extract bounded SSD-flush/HDD-settlement workers and admission helpers into
  a focused daemon ingest module while preserving backpressure and cancellation
  behavior.

## 0.71.12 - 2026-07-12

- Extract ingest settlement event draining and progress projection into a
  focused daemon module while preserving metadata and telemetry ordering.

## 0.71.13 - 2026-07-12

- Extract CLI performance copy/read primitives and sync-policy dispatch into a
  focused module while preserving staged settlement and final-sync accounting.

## 0.71.4 - 2026-07-12

- Re-baseline the roadmap, requirements, architecture, and active TODO campaign
  around bounded folder, dedicated-SSD drive, and tiered appliance profiles.
- Make universal transactional capacity admission, portable backend contracts,
  profile-aware S3, migration, and Mnemosyne integration explicit delivery
  gates while preserving the completed appliance milestone history.

## 0.71.5 - 2026-07-12

- Extract CLI performance SSD residency budgeting and bounded batch admission
  into a dedicated module with capacity-boundary regression coverage.

## 0.71.3 - 2026-07-11

- Complete scoped Garage reconciliation without replacing the live metadata
  index after normal SSD-first ingest has already registered recovered objects.
  The repair job now reaches a durable successful terminal state while existing
  catalogue rows are preserved.

## 0.71.2 - 2026-07-11

- Persist terminal success and failure records for Garage reconciliation repair
  jobs, and mark nonterminal jobs interrupted after daemon restart.

## 0.71.1 - 2026-07-10

- Stream daemon reconciliation phase events to ``store repair --reconcile-s3``
  clients so Garage recovery no longer starts without operator-visible evidence.

## 0.71.0 - 2026-07-10

- Add guarded ``dasobjectstore store repair STORE --reconcile-s3`` recovery
  for uncatalogued Garage objects. The daemon downloads through private SSD
  staging, checksums and settles via normal RemoteS3 ingest, then runs the
  existing metadata repair flow; it never registers a bucket listing as data.

## 0.70.0 - 2026-07-10

- Add daemon-owned `store verify` health checks with optional in-flight payload
  hashing, missing/orphan payload detection, size/hash mismatch reporting, and
  duplicate placement findings.
- Add guarded `store deduplicate` checksum scanning that records verified hashes
  and removes only duplicate metadata rows after explicit confirmation; payload
  files are never deleted automatically.
- Allow `store contents STORE/PREFIX` targets and label directory/file entries
  explicitly in text and JSON output.

## 0.69.75 - 2026-07-10

- Wire `store repair` through the daemon request-family dispatcher so the
  released CLI command reaches the storage handler.

## 0.69.74 - 2026-07-10

- Persist completed ingest placements and inline checksums to live metadata.
- Add daemon-owned `store repair` dry-run/apply recovery for payloads left
  behind by interrupted or historically incomplete metadata commits, preserving
  timestamped SQLite backups and refusing to claim hash verification.
- Recover and document the appliance metadata index after the live SQLite file
  was found empty while managed HDD payloads remained present.

## 0.69.73 - 2026-07-10

- Fix remote-upload admission to accept the canonical `s3_bucket` export label
  emitted by the ObjectStore registry and dashboard.

## 0.69.72 - 2026-07-10

- Move Store contents tree/du rendering into the CLI `store_read` module and
  keep the top-level runner focused on dispatch.

## 0.69.71 - 2026-07-10

- Add password-authenticated remote ObjectStore access with verified HTTPS,
  store-scoped eight-hour Garage connection contexts, explicit JSON secret
  output, and persisted-credential validation.

## 0.69.70 - 2026-07-10

- Add `store objects` and `store list-contents` aliases for the ObjectStore
  contents listing command.

## 0.69.69 - 2026-07-10

- Extract Web screenshot viewport, role, and workspace fixture matrices into a
  dedicated module shared by the visual runner.

## 0.69.68 - 2026-07-10

- Extract GUI authentication bucket normalization and endpoint/enclosure enum
  parsing into a dedicated validation helper module.

## 0.69.67 - 2026-07-10

- Split remote-upload Web styles into a feature-owned Trunk stylesheet while
  preserving shared CSS contract coverage.

## 0.69.66 - 2026-07-10

- Extract GUI daemon response projections and stable administration/job labels
  into `auth_reporting.rs`.

## 0.69.65 - 2026-07-10

- Extract GUI authentication daemon-client submission adapters into
  `auth_clients.rs` and consolidate their unavailable-client error mapping.

## 0.69.64 - 2026-07-10

- Extract standalone GUI API route composition into `auth_router.rs`, keeping
  authentication and administration handlers separate from router assembly.

## 0.69.63 - 2026-07-10

- Extract performance-report artifact rebuild dispatch into the dedicated
  performance report module.

## 0.69.62 - 2026-07-10

- Extract CLI platform probe dispatch into a dedicated read-only probe module.

## 0.69.61 - 2026-07-10

- Extract CLI health output-mode dispatch into a dedicated health runner
  module while preserving shared platform projections.

## 0.69.60 - 2026-07-10

- Extract Store ingest-policy read/update handling into the CLI Store write
  module while preserving typed daemon requests and output formats.

## 0.69.59 - 2026-07-10

- Extract Store create/adopt runtime handlers into a dedicated CLI write
  module while preserving validation and registry behavior.

## 0.69.58 - 2026-07-10

- Extract SubObject CLI runtime handlers and registry report helpers into a
  dedicated command-family module.

## 0.69.57 - 2026-07-10

- Route CLI `object put` through a typed daemon request so staged placement and
  metadata mutation remain behind the authenticated daemon boundary.

## 0.69.56 - 2026-07-10

- Route `store delete` through a typed daemon request with daemon-owned
  metadata cleanup, registry cleanup, authorization, policy allowance, and
  action-time confirmation.

## 0.69.55 - 2026-07-10

- Extract the read-only CLI `store s3-upload` plan renderer into the dedicated
  store-read runner module.

## 0.69.54 - 2026-07-10

- Extract read-only CLI `store list` and `store defaults` handlers into the
  dedicated store-read runner module.

## 0.69.53 - 2026-07-10

- Extract read-only CLI store inspection and policy-validation handlers into a
  dedicated runner module.

## 0.69.52 - 2026-07-10

- Route force disk retirement through a typed daemon-owned request with
  administrator authorization, policy allowance, confirmation, and risk-gated
  metadata mutation.

## 0.69.51 - 2026-07-10

- Route normal disk retirement through a typed daemon-owned request with
  administrator authorization and daemon-selected metadata/timestamp state.

## 0.69.50 - 2026-07-10

- Route ingest queue drain through a typed daemon-owned request with explicit
  authorization, daemon timestamps, and queue-drain reporting.

## 0.69.49 - 2026-07-10

- Persist non-dry-run WebUI object-store creation requests in the daemon-owned
  registry before reporting the administrator job complete.

## 0.69.48 - 2026-07-10

- Route `store drain` through a typed daemon-owned request with daemon-side
  authorization, managed-disk discovery, execution, and report handling.

## 0.69.47 - 2026-07-10

- Isolate remote-upload transfer execution and daemon job lifecycle handling
  behind a dedicated runtime module.

## 0.69.46 - 2026-07-10

- Extract GUI API authentication and administration contracts into a dedicated
  module while preserving route payloads and validation behavior.

## 0.69.45 - 2026-07-10

- Isolate remote-upload progress reporting, telemetry enrichment, and transfer
  rate calculation from the runtime façade.

## 0.69.44 - 2026-07-10

- Isolate remote-upload admission gates, queue snapshots, and backpressure
  permits from transfer execution.

## 0.69.43 - 2026-07-10

- Isolate daemon remote-upload cancellation cleanup and multipart-abort
  handling behind a dedicated runtime module.

## 0.69.42 - 2026-07-10

- Package external-source access for Debian/RPM installations with managed
  udisks mount permissions and automatic read-only traversal preparation.

## 0.69.41 - 2026-07-10

- Extract performance report, JSON artifact, chart, and PDF rendering helpers
  into `crates/dasobjectstore-cli/src/run/performance_report.rs`.

## 0.69.40 - 2026-07-10

- Extract the small Object, Service, Mnemosyne, Pool-marker, and platform probe
  runtime handlers into `crates/dasobjectstore-cli/src/run/command_handlers.rs`.

## 0.69.39 - 2026-07-10

- Extract the Pool command contracts and parser regressions into
  `crates/dasobjectstore-cli/src/cli/pool.rs`, preserving debug-command gates
  and import/repair behavior.

## 0.69.38 - 2026-07-10

- Extract the Disk command contracts and parser regressions into
  `crates/dasobjectstore-cli/src/cli/disk.rs`, preserving destructive
  confirmation and preparation defaults.

## 0.69.37 - 2026-07-10

- Colocate the remaining Store parser regressions with the extracted command
  contracts in `crates/dasobjectstore-cli/src/cli/store.rs`.

## 0.69.36 - 2026-07-10

- Complete extraction of the remaining Store create/adopt/list/drain/delete,
  defaults, validation, and S3-upload CLI contracts into the command-family
  module.

## 0.69.35 - 2026-07-10

- Extract the Store dispatcher, ingest-policy, and contents CLI contracts with
  colocated parser coverage; destructive store command contracts remain in the
  next split slice.

## 0.69.34 - 2026-07-10

- Extract Service CLI argument contracts and colocate Docker Compose parser
  regressions in the command-family module.

## 0.69.33 - 2026-07-10

- Extract Object CLI argument contracts and colocate their parser regressions
  in the command-family module.

## 0.69.32 - 2026-07-10

- Extract SubObject CLI argument contracts and colocate their parser regression
  in the command-family module.

## 0.69.31 - 2026-07-10

- Move ingest parser regression tests beside the extracted CLI ingest command
  family, leaving root CLI tests focused on dispatcher behavior.

## 0.69.30 - 2026-07-10

- Complete extraction of the ingest status, queue, drain, and direct-import
  argument contracts into the CLI ingest command-family module.

## 0.69.29 - 2026-07-10

- Extract the ingest files/directive argument parser into its own CLI command
  family module without changing daemon request behavior or wire contracts.

## 0.69.28 - 2026-07-10

- Document the authenticated ingest-policy workflow, explicit server-local
  direct-import route, preflight fallback interpretation, and copy-aware HDD
  worker admission for operators.

## 0.69.27 - 2026-07-10

- Enrich ingest preflight route explanations with the daemon-resolved mount
  point, filesystem, backing-device source, and major:minor identifier, while
  reporting explicit unknown values when topology verification is unavailable.

## 0.69.26 - 2026-07-10

- Emit a daemon preflight route explanation before source content is read and
  render it in CLI and embedded TUI progress, including source topology,
  classified origin, store ingest mode, landing mode, and routing reason.

## 0.69.25 - 2026-07-10

- Require explicit operator intent for direct local landing: normal
  `ingest files` is now SSD-first, while `ingest direct-import` remains the
  policy-gated direct-HDD route after daemon topology verification.

## 0.69.24 - 2026-07-10

- Package the `dasobjectstore-admin` peer group and add the Web/daemon service
  user to it so daemon-side policy mutation can verify the trusted Web process
  boundary without trusting a browser-supplied administrator claim.

## 0.69.23 - 2026-07-10

- Replace the planner-only Web ObjectStore configure action with an
  authenticated ingest-policy endpoint and dashboard control that reports the
  current landing mode and forwards the logged-in administrator identity.

## 0.69.22 - 2026-07-10

- Add the daemon-backed `store ingest-policy` CLI command for policy inspection
  and authenticated updates; Unix peer credentials now gate policy mutation to
  local administrators.

## 0.69.21 - 2026-07-10

- Add a daemon-owned object-store ingest-policy update contract that preserves
  the existing policy, validates the resulting store policy, supports dry runs,
  and requires explicit confirmation before enabling direct-HDD ingest.

## 0.69.20 - 2026-07-10

- Add deterministic high-frequency progress coverage proving byte-only daemon
  events are bounded before socket delivery while preserving the latest frame.

## 0.69.19 - 2026-07-10

- Exercise USB, Web, and Remote S3 origins through the staged SSD executor
  path under a direct-capable policy, with explicit SSD-stage and SSD-flush
  progress assertions.

## 0.69.18 - 2026-07-10

- Add daemon executor route-plan coverage proving USB, Web, and Remote S3
  submissions select SSD-first under a direct-capable store policy.

## 0.69.17 - 2026-07-10

- Add executor-level external-ingress regression coverage proving USB, Web,
  and Remote S3 remain SSD-first even when the target store permits direct HDD.

## 0.69.16 - 2026-07-10

- Render daemon-provided source-read, SSD-write, and aggregate HDD-write
  phase rates explicitly in the embedded ingest TUI.

## 0.69.15 - 2026-07-10

- Add deterministic metadata fan-out coverage proving multiple physical-disk
  writers overlap while the source is read once and every target is verified.

## 0.69.14 - 2026-07-10

- Add multi-target TUI regression coverage for simultaneous HDD assignments,
  copy numbers, and non-zero per-disk rates while retaining existing one-read,
  no-preflight-hash, and ingress-policy tests.

## 0.69.13 - 2026-07-10

- Populate ingest worker telemetry for source reads, SSD staging, HDD writing,
  and durability finalization on every progress frame. The TUI queue panel now
  names all scan/source/SSD/HDD/verification lanes and worker activity.

## 0.69.12 - 2026-07-10

- Emit an explicit HDD-placement progress transition after target reservation,
  including every assigned disk/copy at zero bytes before the first write.
  Existing coalescing preserves this assignment transition for the TUI.

## 0.69.11 - 2026-07-10

- Add daemon-provided short-window source-read, SSD-write, and aggregate HDD
  write rates to ingest progress telemetry, with stale and finalization rates
  reported as zero while existing per-target rates remain authoritative.

## 0.69.10 - 2026-07-10

- Make default HDD settlement admission copy-aware and permit up to four
  concurrent distinct HDD target sets. Three- and four-disk pools no longer
  default to two writers; redundant-copy jobs remain bounded by the number of
  complete, distinct disk sets available.

## 0.69.9 - 2026-07-10

- Separate bounded daemon Unix-socket lanes for long-running ingest and
  control requests. Active ingest streams can no longer monopolize socket
  acceptance or the capacity reserved for status, inventory, and cancellation
  work; exhausted lanes return a typed ``server_busy`` response.

## 0.69.8 - 2026-07-10

- Let normal local-folder ingest provide a local-server hint, then verify its
  mount and device topology in the daemon. Only a verified, non-removable
  local block device may remain eligible for policy-approved direct HDD
  landing; USB, network, FUSE, virtual, and unknown sources fail closed to
  SSD-first.

## 0.69.7 - 2026-07-10

- Replace lifetime-average active-HDD write rates with bounded short-window
  samples that decay to zero when copying stalls and remain zero in durability
  finalization states.

## 0.69.6 - 2026-07-10

- Restore CLI and Debian-package builds after the direct-HDD durability update
  by rendering the explicit HDD ``fsync`` and atomic-rename progress stages.

## 0.69.5 - 2026-07-10

- Expose direct-HDD per-target ``fsync`` and atomic-rename finalization states
  in daemon ingest events, including their measured durations. The embedded TUI
  now identifies the active finalization state and reports zero current write
  rate while the target is not copying bytes.

## 0.69.4 - 2026-07-10

- Keep only the latest byte-progress snapshot between 100 ms embedded-TUI
  redraws, while rendering pipeline, HDD-target, and terminal transitions
  immediately.

## 0.69.3 - 2026-07-10

- Classify mounted-disk ingest as USB SSD-first and require the target store's
  direct-to-HDD policy for every server-local direct-import request.

## 0.69.2 - 2026-07-10

- Coalesce daemon ingest progress by a 1 MiB or 100 ms cadence before it reaches
  Unix-socket clients, while immediately preserving pipeline transitions, HDD
  target assignments, and terminal progress frames.
- Read each direct-to-HDD source once and fan out bounded concurrent writes to
  distinct HDD targets, with in-flight checksums and per-target `fsync` before
  atomic placement.

## 0.69.1 - 2026-07-10

- Make normal file ingest bypass pre-copy strict conflict hashing so direct
  server-to-HDD paths calculate checksums only while copying; retain
  ``--strict`` as the explicit preflight deduplication mode.

## 0.69.0 - 2026-07-09

- Preserve marker-provided DAS bay labels in daemon appliance telemetry,
  current capacity and disk IO API summaries, and per-disk IO series while the
  authoritative physical enclosure/bay registry remains future work.

## 0.68.0 - 2026-07-09

- Add a product-neutral floundeR telemetry chart contract for shared Web
  dashboard, API export, and Grammateus report consumers without
  DASObjectStore-specific chart hard-coding.

## 0.67.0 - 2026-07-09

- Add floundeR telemetry render-plan support that splits observed series into
  non-interpolated segments and emits labelled gaps for missing samples,
  service restarts, unavailable counters, unknown devices, and collection
  intervals.

## 0.66.0 - 2026-07-09

- Add versioned Mnemosyne floundeR appliance telemetry data contracts covering
  line charts with gaps, point and step summaries, capacity bands, per-disk IO
  traces, small multiples, missing intervals, and per-device metadata.

## 0.65.0 - 2026-07-09

- Add a stable Home throughput telemetry chart with fixed axes, bounded labels,
  and an empty-sample state so telemetry refreshes do not resize dashboard
  cards or overlap text.
- Refresh the selected Home telemetry window on a fixed browser cadence while
  preserving the existing authenticated dashboard load/error states.

## 0.64.0 - 2026-07-09

- Add a global Home telemetry window control for 1 hour, 1 day, 10 days, and
  3 months, with the Home API filtering daemon-backed telemetry summaries by
  the selected window.
- Render the Home telemetry window selector in the Web console and include the
  selected window in the throughput metric state.

## 0.63.0 - 2026-07-09

- Add telemetry-backed Home dashboard cards for Disk IO, CPU usage, and
  logged-in users, with explicit unavailable states when daemon appliance
  telemetry has not been written yet.

## 0.62.5 - 2026-07-09

- Skip strict direct-import duplicates before HDD copy even when a previous
  interrupted run left the content-addressed payload on disk without a live
  metadata row, while preserving inline hashing for genuinely new files.

## 0.62.4 - 2026-07-09

- Prefer daemon appliance telemetry for the Web Home dashboard Capacity,
  seven-day Throughput, and Memory Stress cards when telemetry samples are
  available, while preserving the existing filesystem, throughput JSON, and
  ``/proc/meminfo`` fallbacks.
- Bound Home dashboard Docker object-service probes so a missing or stalled
  Docker CLI cannot block the Web dashboard route.

## 0.62.3 - 2026-07-09

- Skip existing objects before direct-to-HDD or SSD ingest work when the
  configured conflict policy can prove the incoming file already matches
  recorded metadata, avoiding expensive duplicate HDD copies that fail only at
  final placement.

## 0.62.2 - 2026-07-09

- Fix the standalone Web ObjectStore browser so browse, file download, and
  folder archive requests delegate the authenticated local browser user to the
  daemon instead of authorizing as the ``dasobjectstore`` service account.
- Restrict object-browser delegated authorization to root or the packaged
  daemon service peer and add regression coverage for trusted service
  delegation and rejected non-service impersonation.

## 0.62.1 - 2026-07-09

- Fix server-local ``ingest direct-import`` so checksum calculation happens
  inline during HDD copy rather than as a producer-side source prehash that
  starves the HDD worker pool.
- Add direct-to-HDD object copy support that streams to a temporary HDD payload,
  calculates SHA-256 during the write, and renames into the content-addressed
  object path once the hash is known.
- Update direct-import progress accounting so live TUI displays HDD write
  activity and active disk transfers instead of a misleading source-read
  hashing phase.

## 0.62.0 - 2026-07-09

- Persist Garage store-scoped credentials in a daemon-owned managed registry
  with private file permissions and auditable issued, reused, and rotated
  events.
- Reuse persisted Garage credentials during repeated ``dasobjectstore service
  provision`` runs instead of minting replacement keys from the ObjectStore
  registry every time.
- Add ``dasobjectstore service provision --rotate-credentials`` for explicit
  credential rotation, with provisioning output that reports credential registry
  path and issued/reused/rotated counts without exposing S3 secret material.
- Package the protected object-service state directory for DEB/RPM installs and
  document the credential custody and rotation workflow for S3 uploads.
- Wire daemon appliance telemetry to report managed-HDD capacity and Linux
  `/proc/diskstats` read/write IO rates using retained cadence-aware samples.
- Add appliance session telemetry for active standalone Web sessions, remote
  easyconnect agents, distinct logged-in users, and local administrator/operator
  session counts where host group data is readable.
- Bound the appliance telemetry JSON history with raw samples for the last hour,
  one-minute buckets through one day, ten-minute buckets through ten days, and
  hourly buckets through three months.
- Preserve corrupt telemetry JSON for operator inspection before starting a
  fresh schema-valid history, with regression coverage for recovery, atomic
  rewrite cleanup, missing-data markers, and disk/enclosure identity retention.
- Add an authenticated daemon appliance telemetry API command that returns
  current summaries, fixed-point chart series, available windows, per-disk IO,
  capacity/session history, and missing-data intervals from the managed state.
- Downsample appliance telemetry API chart series by requested window and add
  regression coverage for authorization, missing-data gaps, and bounded
  three-month responses.

## 0.61.2 - 2026-07-09

- Add active HDD transfer telemetry to daemon ingest progress events, including
  file index, target disk, copy number, transferred bytes, total bytes, and
  transfer rate for each active HDD settlement worker.
- Render an HDD Landing pane in the upload/direct-import TUI so server-local
  direct imports expose the same per-disk active transfer visibility expected
  from benchmark runs.
- Show HDD worker active/idle counts in the upload TUI queue summary to make
  ``--hdd-workers`` concurrency visible during live imports.

## 0.61.1 - 2026-07-09

- Decouple Garage Docker Compose rendering from static ObjectStore bucket lists
  and default Garage key environment variables so adding an ObjectStore does not
  require rebuilding or restarting the object-service container.
- Add ``dasobjectstore service provision`` to apply the live ObjectStore
  registry through the daemon, creating Garage buckets and grants against the
  running service.
- Document Garage bucket provisioning and S3 credential custody as
  DASObjectStore-managed operations rather than manual Docker Compose shell
  environment workflows.

## 0.61.0 - 2026-07-09

- Rework ``dasobjectstore ingest direct-import`` so it materially mirrors
  ``ingest files`` for endpoint, source directory, object type, copies,
  ``--hdd-workers``, conflict policy, ``--tui``, and ``--dry-run`` options,
  while submitting an explicit daemon local direct-to-HDD ingress origin.
- Remove the legacy single-object direct-import CLI shape that required
  ``--disk-id``, ``--destination``, ``--expected-sha256``, ``--policy-file``,
  and a confirmation phrase.
- Add a stable ``local_server_direct_import`` ingress-origin wire value so the
  daemon cannot silently route explicit direct imports through SSD staging.
- Update README and user/reference documentation for server-local direct-HDD
  directory imports and remove stale direct-import JSON output documentation.

## 0.60.9 - 2026-07-09

- Simplify Web Local Access group creation and user-to-group mapping by removing
  dry-run preview buttons and visible confirmation phrase entry, replacing both
  flows with explicit acknowledgement checkboxes while preserving daemon-side
  administrator markers.
- Update Local Access terminology to "data access account or tenant group" and
  "Map user to tenant group" to align the DASObjectStore page with Prosopikon
  tenant-access language.
- Pick up Prosopikon shared role-template and local-access editor widget exports
  for the Web console dependency set.

## 0.60.8 - 2026-07-09

- Add server-side easyconnect API contract coverage for session revocation,
  eight-hour renewal semantics, rotated renewal-token responses, and standalone
  local-user ObjectStore grant filtering.
- Add standalone easyconnect auth-context route regressions for invalid,
  expired, and revoked persisted local sessions.
- Add remote-upload runtime regression coverage for failed paired uploads that
  report active-upload renewal progress, clean abandoned session state, release
  S3 admission capacity, and preserve failed daemon job status.
- Add a file-backed remote easyconnect paired-session store for daemon runtime
  persistence with revocation, renewal token rotation, expiry, actor matching,
  and per-ObjectStore write authorization coverage.
- Wire daemon remote easyconnect session revocation and renewal commands to the
  persisted paired-session store, including expiry extension and rotated
  renewal-token responses.
- Add daemon-backed remote easyconnect pairing create, approve, and exchange
  handling that persists paired sessions and filters ObjectStore inventory
  through persisted remote-upload session grants.
- Tighten remote-upload ObjectStore inventory authorization with denial tests
  for non-writer sessions, non-S3/read-only stores, and missing writer-group
  diagnostics.
- Add remote-client easyconnect regression coverage for successful, denied, and
  expired pairing callbacks, paired upload sessions, renewal metadata states,
  and local rejection of expired sessions before stored credentials are used.
- Render remote easyconnect daemon upload job events in
  ``dasobjectstore-remote upload --submit-to-daemon`` with percent, byte/unit
  counters, stage, and daemon message/failure details, while allowing
  ``--no-progress`` to suppress intermediate rows.
- Render daemon-recorded remote-upload progress in Web Activity task rows so
  browser refresh, disconnect, and reconnect recover current transfer stage,
  byte counters, percent complete, and daemon messages from persisted job state.
- Populate remote-upload progress with session-renewal status telemetry from
  paired easyconnect session renewal metadata.
- Populate remote-upload progress with active HDD writer count and pending
  verification-state telemetry derived from daemon ingest telemetry.
- Populate remote-upload progress with non-zero SSD stage and HDD landing
  queue-depth telemetry from the daemon admission gate snapshot.
- Derive remote-upload S3 transfer-rate telemetry from daemon byte progress
  timestamps when transfer producers do not provide an explicit rate.
- Wire easyconnect/AWS CLI remote-upload submissions to populate source scan
  count and staged-byte telemetry from the remote client's source inventory.
- Add a typed daemon remote-upload progress telemetry payload covering source
  scan count, staged bytes, S3 transfer rate, SSD/HDD queue depths, active HDD
  writers, verification state, and session-renewal status.
- Add a concrete daemon remote-upload cancellation cleanup runtime for managed
  SSD stage cleanup, local session/pairing/browser-handoff state cleanup, and
  AWS CLI multipart aborts with managed-root path containment checks.
- Wire remote upload transfer-worker execution to cancellation cleanup plans so
  failed transfers can return daemon-visible cleanup reports without holding S3
  admission capacity during cleanup.
- Include Garage bootstrap environment variables in rendered production Compose
  YAML so the selected Garage image can start with ``--default-bucket`` using a
  project-local ``.env`` file rather than failing after container creation.

## 0.60.7 - 2026-07-09

- Add a daemon runtime cleanup worker facade for remote-upload cancellation
  plans so cleanup execution reports per-action success or failure and
  continues after non-blocking cleanup failures.
- Add a typed daemon runtime cleanup plan for cancelled or interrupted remote
  uploads, covering partial SSD staging, failed multipart uploads, abandoned
  sessions, expired pairings, and interrupted browser handoffs.
- Surface S3-compatible object-service status in the Web Home dashboard,
  including active state, bind address, port, service state, and a remote-ready
  endpoint URL for Mnemosyne ecosystem clients.
- Extend the top-level runtime status healthcheck payload with object-service
  remote readiness and remote URL fields.
- Align daemon-managed Garage service defaults with production remote upload by
  reporting a non-loopback object-service endpoint.

## 0.60.6 - 2026-07-09

- Wire ``dasobjectstore-remote upload --submit-to-daemon`` through the typed
  easyconnect daemon upload route, including source-byte accounting, redacted
  display arguments, and AWS session environment handoff.
- Add a typed daemon API, client helper, and request-handler route for
  easyconnect AWS CLI remote-upload jobs so submissions reach the
  admission-gated runtime executor.
- Make rendered object-service Compose bind addresses explicit, defaulting the
  CLI render path to ``0.0.0.0`` for remote-upload endpoints while retaining a
  configurable ``--bind-address`` override for loopback-only deployments.
- Improve ``dasobjectstore status`` object-service reporting so Docker
  loopback-only port bindings are detected and surfaced as unsuitable for
  remote upload clients.

## 0.60.5 - 2026-07-09

- Add a daemon runtime easyconnect AWS CLI upload-job executor that constructs
  remote-upload jobs and S3 transfer plans before running them through the
  admission-gated worker.
- Add a daemon AWS CLI remote-upload byte-transfer adapter that runs concrete
  S3-compatible transfer commands through the admission-gated worker and
  records completion byte progress.
- Fix packaged standalone Web login by storing the Prosopikon-backed
  DASObjectStore local auth registry under the writable appliance state
  directory, ``/var/lib/dasobjectstore/auth``, instead of Prosopikon's
  product-level default root.

## 0.60.4 - 2026-07-09

- Add a typed daemon remote-upload byte-transfer adapter so concrete
  S3/object-service transfer implementations run through the admission-gated
  worker and shared job-progress recorder.
- Add live byte-progress reporting to the daemon remote-upload transfer worker
  so concrete byte-transfer implementations can persist intermediate job
  progress while admission capacity is held.
- Add daemon remote-upload queue observers that derive SSD staging, HDD
  landing, and verification depths from daemon ingest telemetry before
  admission decisions.
- Add a daemon remote-upload S3 transfer worker facade that acquires admission
  capacity, records running/final job states, executes a byte-transfer closure,
  and releases capacity after completion or failure.
- Fix the standalone web server startup panic caused by duplicate
  ``/api/v1/workspaces/remote-upload`` route registration during Axum router
  assembly.
- Include remote-upload daemon jobs in GUI activity and admin job rendering so
  the latest daemon job model remains buildable and visible through the web
  API.

## 0.60.3 - 2026-07-09

- Add daemon job registry persistence for remote-upload S3 transfer summaries
  so transfer attempts can be queried through the common job status/list path.
- Add the stable ``remote_upload`` daemon job kind and map remote-upload S3
  transfer job summaries into the shared daemon job event model for completed,
  waiting, rejected, and failed transfers.
- Add a daemon remote-upload S3 transfer job wrapper that records job identity,
  target ObjectStore, source bytes, admission/transfer outcome, and runtime
  queue state while enforcing the central admission gate before transfer code
  runs.
- Include Prosopikon in ``make pull`` sibling repository discovery and add a
  Web packaging preflight that verifies the local Prosopikon checkout exposes
  the required ``auth`` and ``pam`` features before Trunk starts, avoiding the
  misleading crates.io ``prosopikon-core`` feature-resolution failure during
  ``make deb`` and ``make rpm``.

## 0.60.2 - 2026-07-09

- Add a daemon remote-upload S3 transfer execution wrapper that acquires an
  admission permit before invoking worker transfer code and releases capacity
  after success or transfer failure.
- Add an RAII-style daemon remote-upload S3 transfer permit so concrete upload
  workers can reserve bounded transfer capacity and release it safely on
  completion or failure.
- Add a daemon runtime remote-upload admission gate that tracks active S3
  transfers plus SSD staging, HDD landing, and verification queue depths before
  accepting more remote intake.
- Wire remote-upload admission decisions into the daemon request/response,
  request handler, and typed client boundary so upload executors can ask the
  daemon before admitting more intake.
- Add daemon remote-upload admission decisions for SSD pressure, S3 transfer
  concurrency, SSD staging, HDD landing, and verification queue limits.
- Promote ingress-origin classification into the core domain crate and include
  ``remote_s3``/``ssd_first`` in remote S3 upload plans and CLI output.
- Advertise shared ``web_upload``, ``remote_s3``, ``synoptikon``, and
  ``mneion`` ingress placement contracts through Web remote-upload and
  Mnemosyne/Synoptikon binding payloads.
- Update default HDD landing worker fan-out to
  ``max(managed_hdd_count - 2, 2)`` capped by available HDDs, with one worker
  only for one-HDD/degraded cases.
- Reject duplicate managed HDD disk IDs in the daemon settlement scheduler so
  active writers and redundant object copies remain tied to distinct physical
  disks.
- Add a shared remote-upload backpressure policy and surface it through
  easyconnect handoff, Web remote-upload workspace payloads, and remote S3
  upload plans.
- Carry typed ingress origin through daemon file-ingest requests, default
  legacy requests to ``local_server``, and have the daemon runtime use the
  request origin when deciding SSD-first versus direct-to-HDD landing.
- Route local-server daemon file ingest through direct-to-HDD landing when the
  target store policy explicitly uses ``DirectToHdd``, hashing sources before
  daemon-selected verified HDD settlement and avoiding SSD payload staging.
- Add daemon ingress-origin classification with stable ``remote_s3``,
  ``web_upload``, ``local_server``, ``synoptikon``, and ``mneion`` names, and
  advertise ``ssd_first`` landing mode for remote easyconnect upload handoffs.
- Route ``dasobjectstore-remote upload`` through paired easyconnect ObjectStore
  grants so users pass ObjectStore names, the client derives bucket routing,
  and appliance-issued session credentials are used for S3 transfer planning.
- Define the remote easyconnect browser-to-local-agent upload handoff contract
  with loopback-only agent URLs, explicit confirmation text, relative-path
  privacy, byte-total validation, and named unreachable/cancelled failure
  states.
- Add a Web ``Remote Upload`` drag/drop selection panel that captures browser
  file/folder metadata, target ObjectStore choice, byte totals, folder counts,
  largest-file summaries, and an explicit paired-agent handoff state.
- Delegate standalone DASObjectStore authentication registry, session, token,
  and local PAM plumbing to Prosopikon while preserving existing DAS route
  response contracts.
- Mark DEB/RPM native PAM dependencies with the Prosopikon authentication
  dependency marker for package infrastructure.

## 0.60.1 - 2026-07-09

- Add the authenticated Web ``Remote Upload`` workspace with easyconnect
  ObjectStore visibility filtering, writer readiness, capacity warning, export
  state, and upload-allowed summaries for paired remote agents.
- Add ``dasobjectstore ingest files --hdd-workers`` and daemon-side validation
  so operators can explicitly set HDD settlement fan-out while preventing more
  concurrent workers than managed HDDs.
- Default normal daemon file ingest to detected managed HDD count minus two,
  bounded to at least one worker, so SSD staging can continue while bounded HDD
  settlement drains concurrently instead of falling back to a stale single
  worker policy.

## 0.60.0 - 2026-07-09

- Add daemon-owned remote easyconnect ObjectStore grant filtering so remote
  upload sessions only list ObjectStores readable by the authenticated actor
  and only grant upload rights when daemon writer authorization allows ingest.

## 0.59.1 - 2026-07-09

- Rename the standalone Users/Groups console to Local Access, declare the
  DASObjectStore Prosopikon authentication framework as `Hybrid`, expose
  device-token readiness metadata, and start rendering Prosopikon-owned local
  user/group/membership selector widgets in the Web console.

## 0.59.0 - 2026-07-09

- Set remote easyconnect upload sessions to an eight-hour default contract,
  define renewal timing and token-rotation semantics, expose the policy through
  daemon and remote-client contracts, and redact stored renewal tokens from
  remote client support output.

## 0.58.0 - 2026-07-09

- Add server-side remote easyconnect pairing/session API contracts and typed
  daemon client methods for discovery, pairing creation, browser approval,
  session exchange, revocation, and renewal.

## 0.57.0 - 2026-07-09

- Implement the client-side ``dasobjectstore-remote easyconnect`` browser
  launch flow with loopback callback binding, timeout handling, ``--no-browser``
  fallback, one-time pairing result capture, and redacted exchange-code output.

## 0.56.0 - 2026-07-09

- Add paired-appliance remote client configuration storage for easyconnect
  sessions, including temporary upload credentials, expiry and renewal metadata,
  default ObjectStore selection, preservation across ``config set``, and
  redacted ``config show`` output.

## 0.55.1 - 2026-07-09

- Reframe the standalone Web Users/Groups console as a Prosopikon-aware local
  appliance capability mapping view while preserving the existing
  ``workspaces/users-groups`` API route.

## 0.55.0 - 2026-07-09

- Add the public ``dasobjectstore-remote easyconnect <host-or-ip>`` contract
  command with stable discovery URL, browser-login URL, local callback/polling
  lifecycle, failure-state, and JSON output semantics for the planned
  browser-approved remote upload pairing flow.

## 0.54.25 - 2026-07-09

- Improve Web ObjectStore browser placement fidelity with SSD landing,
  verified settled HDD, external endpoint, pending, degraded, missing,
  redownload-required, and unavailable state summaries.

## 0.54.24 - 2026-07-09

- Render DASObjectStore performance report figures as container-generated
  ggplot2 PNG assets and embed them in the formal Grammateus PDF instead of
  printing chart alt text or raw benchmark JSON.

## 0.54.23 - 2026-07-09

- Add the Web ObjectStores browser panel with authenticated daemon-backed
  object metadata loading, endpoint selection, breadcrumbs, folder navigation,
  sortable file tables, readiness/lifecycle badges, and placement badges.

## 0.54.22 - 2026-07-09

- Remove full benchmark JSON payloads from formal performance report bodies and
  replace them with concise reproducibility provenance so chart sections render
  without thousands of pages of raw JSON.

## 0.54.21 - 2026-07-09

- Add daemon-authorized ObjectStore folder archive downloads with verified
  managed-HDD preflight, bounded streaming ``tar.gz`` generation, and standalone
  Web API headers that expose source byte and file counts before the stream.

## 0.54.20 - 2026-07-09

- Promote performance recommendation rationale into its own report section so
  it does not visually crowd the recommendation table in formal PDFs.

## 0.54.19 - 2026-07-09

- Add explicit spacing before performance report rationale text so the
  recommendation table remains visually separated in formal PDFs.

## 0.54.18 - 2026-07-09

- Add daemon-authorized individual ObjectStore file download resolution and a
  standalone Web API route that streams verified settled HDD copies with safe
  download headers.
- Compact the visible DASObjectStore performance report metadata and early
  recommendation tables so long identifiers, hashes, paths, and quantitative
  values do not overflow formal PDF table bounds.

## 0.54.17 - 2026-07-09

- Reduce and constrain the Mnemosyne Biosciences login wordmark so the brand
  lockup reads as a balanced signature rather than dominating the appliance
  login pane.

## 0.54.16 - 2026-07-09

- Add first-class ObjectStore reader-group and authenticated public-read policy
  fields, and enforce them for daemon-backed ObjectBrowser metadata access.
- Align DASObjectStore performance report metadata with the shared Grammateus
  ``dasobjectstore-performance`` template so rebuilt PDFs from existing JSON
  artifacts render with the required Run ID, QR provenance, and signature table.

## 0.54.15 - 2026-07-09

- Fix the packaged Grammateus report wrapper to invoke the
  ``grammateus/report:0.8.1`` provider image through its configured
  ``grammateus_markdown_pdf`` entrypoint instead of passing a duplicate command
  argument.

## 0.54.14 - 2026-07-09

- Declare Docker Buildx as a formal report-provider dependency because the
  Grammateus/floundeR provider build uses Docker named build contexts.
- Document the Debian and Docker CE package-name differences for Buildx so
  appliance installs can repair the provider build path reproducibly.

## 0.54.13 - 2026-07-09

- Add a `make report-provider` build target that initialises the formal
  Grammateus/floundeR PDF report container through the Grammateus-owned
  `grammateus_report_provider` installer.
- Run the report-provider initialisation target before `make deb` and
  `make rpm` package assembly so report-enabled appliance builds do not depend
  on a later ad hoc Docker pull.
- Prewarm the packaged report provider during DEB/RPM configuration when the
  Grammateus installer is available, and report the exact repair command when
  it is not.

## 0.54.12 - 2026-07-09

- Move Web performance-report rebuild scratch space out of systemd private
  ``/tmp`` and into ``/var/lib/dasobjectstore/report-rebuild`` so Docker can
  bind-mount the renderer inputs and outputs.
- Package the report rebuild scratch directory through tmpfiles and DEB/RPM
  post-install setup.

## 0.54.11 - 2026-07-09

- Add the packaged ``dasobjectstore`` service user to the ``docker`` group
  during DEB/RPM configuration so Web performance-report rebuilds can launch the
  Grammateus renderer container.
- Improve the packaged report-renderer wrapper diagnostics when the Web service
  cannot access the Docker API socket.

## 0.54.10 - 2026-07-09

- Package a DASObjectStore-owned ``gnostikon-workflow-control`` compatibility
  wrapper for Grammateus PDF rendering so local DEB/RPM installs no longer
  depend on a noninstallable external renderer package.
- Keep Docker/container runtime as the formal report-rendering dependency and
  teach the CLI to prefer the packaged wrapper before falling back to a
  developer-provided ``gnostikon-workflow-control`` command.

## 0.54.9 - 2026-07-09

- Add ``gnostikon-workflow-control`` to Mnemosyne sibling discovery for
  ``make pull`` so the Grammateus report handoff source is kept current with
  DASObjectStore development checkouts.
- Declare ``gnostikon-workflow-control`` and the Docker command/container
  runtime as required DEB/RPM runtime dependencies for the supported Web
  performance-report rebuild workflow.
- Clarify CLI and user documentation for formal performance PDF rendering so
  missing Grammateus handoff dependencies are treated as packaging/install
  faults rather than optional developer tooling.

## 0.54.8 - 2026-07-09

- Add a per-process GUI API health instance identifier so the Web console can
  detect server restarts even when the product version is unchanged.
- Tighten the connected Web session heartbeat to poll server health every five
  seconds, require the server version and instance identity to match the
  authenticated session, and immediately clear tokens/unmount authenticated
  pages when the server is unreachable, restarted, changed version, or rejects
  the session.

## 0.54.7 - 2026-07-09

- Refresh the Web Users/Groups workspace after successful live local group
  creation or user assignment so writer groups and assignment controls update
  immediately without a browser reload.
- Reset stale local group creation form state after successful submission and
  seed the assignment form with the newly created group for a clearer operator
  journey.

## 0.54.6 - 2026-07-09

- Fix Web build warnings by retaining the session heartbeat interval for effect
  cleanup and removing an unnecessary mutable PDF download blob option binding.

## 0.54.5 - 2026-07-09

- Simplify Web ObjectStore creation so operators choose store name, writer
  group, mounted enclosure, object type, class, redundancy, export mode, and
  visibility while S3 bucket, SSD root, retention, capacity behavior, and
  writeable state are derived from product policy.
- Add mounted enclosure choices to the ObjectStores dashboard payload and block
  Web creation until an administrator has at least one mounted DAS enclosure to
  anchor the store.
- Default minimal Web/API ObjectStore create requests to generated-data,
  ``naive`` object type, retain-until-deleted retention, writer-group writeable
  state, and a bucket name derived from the store name.

## 0.54.4 - 2026-07-09

- Make Web local group creation idempotent for host groups that already exist,
  adopting them instead of failing a live `groupadd` operation.
- Reconcile successful live local group creation and membership assignment into
  `/opt/dasobjectstore/groups.json` so existing OS writer groups become visible
  to ObjectStore policy and the Users/Groups workspace.

## 0.54.3 - 2026-07-09

- Hide Web enclosure preparation controls unless the API can advertise a valid
  unprepared DAS enclosure candidate for an administrator session.
- Block Web enclosure preparation requests against mount roots that already
  contain DASObjectStore managed enclosure metadata; deliberate destructive
  re-preparation remains a CLI-only workflow.

## 0.54.2 - 2026-07-09

- Invalidate standalone Web browser session tokens on server startup so a
  service restart forces users to sign in again.
- Add Web session heartbeat handling that automatically logs out invalidated
  sessions and shows a disconnected message when the server is unreachable,
  clearing the message when the Web API responds again.

## 0.54.1 - 2026-07-09

- Refine the Web login page Mnemosyne Biosciences wordmark sizing and
  centering so the brand pane reads as a composed identity lockup rather than a
  large illustration.

## 0.54.0 - 2026-07-09

- Add an authenticated Activity Reporting card with drag-and-drop benchmarking
  JSON upload for rebuilding formal DASObjectStore performance reports.
- Stream rebuilt performance reports back to the browser as PDF downloads using
  the existing `dasobjectstore performance-report` Grammateus rendering path.
- Add bounded report-rebuild request handling, schema validation, renderer
  timeout handling, Web upload/download helpers, and documentation for the
  Activity reporting workflow.

## 0.53.5 - 2026-07-09

- Add the full Mnemosyne Biosciences wordmark to the Web login page using a
  trimmed packaged asset and responsive login-page sizing.
- Keep the compact Mnemosyne icon treatment for authenticated navigation while
  extending screenshot regression checks to validate the login wordmark.

## 0.53.4 - 2026-07-09

- Replace the Web UI boxed placeholder brand mark with the Mnemosyne
  Biosciences icon asset in the login lockup and authenticated top bar.
- Extend Web screenshot regression checks to assert the packaged Mnemosyne
  brand icon is present and visibly rendered.

## 0.53.3 - 2026-07-09

- Fix standalone Web administrator detection so sudo-derived authority is
  resolved for the authenticated local session username rather than the Web
  service process account.
- Serve standalone dashboard admin affordances through authenticated routes so
  Enclosure and ObjectStore Web controls reflect the logged-in local user's
  sudo status and group membership.

## 0.53.2 - 2026-07-09

- Extend the Web screenshot regression harness into role-aware end-to-end
  workflow coverage for viewer and administrator sessions, including enclosure
  preparation, ObjectStore creation, SubObject planning, local group
  administration, Activity task visibility, and Bioinformatics readiness.
- Add deterministic mocked daemon responses for Web workflow planning,
  administrator job acceptance/status, local group dry-run/live submissions,
  and API-derived Bioinformatics readiness/context cards.

## 0.53.1 - 2026-07-09

- Document administrator Web workflow operation, permission boundaries, daemon
  audit expectations, failed-job recovery, and Bioinformatics readiness
  semantics for operators.

## 0.53.0 - 2026-07-09

- Add Bioinformatics derivation-source API records for ObjectStore metadata,
  SubObject metadata, object-type assignments, endpoint/export state, and
  Mneion/Mnemosyne governance bindings.
- Render derivation-source cards generically in the Yew Bioinformatics page so
  readiness evidence is API-owned rather than hard-coded in browser workflow
  paths.
- Document the Bioinformatics derivation-source contract as the handoff point
  for live ObjectStore/SubObject and Mneion metadata aggregation.

## 0.52.0 - 2026-07-09

- Add Bioinformatics context views for sequencing run provenance, object
  lineage, basecalling readiness, genome/transcriptome workflow handoff, and
  Mnemosyne governance binding state.
- Extend the Bioinformatics Web/API contract with read-only context cards for
  provenance, lineage, workflow handoffs, and project/governance bindings.
- Document that Bioinformatics context cards are informational and API-owned
  until ObjectStore/SubObject metadata and Mneion bindings drive live state.

## 0.51.0 - 2026-07-09

- Replace the Bioinformatics Web placeholder with object-type readiness cards
  for BAM, CRAM, POD5, FASTQ/FASTQ.GZ, FASTA, VCF/BCF, GFF/GTF, and ENA/SRA
  data families.
- Extend the Bioinformatics workspace API contract with readiness-card
  metadata covering category, state, workflow intent, handoff target, and
  required metadata while preserving existing supported-object-type fields.
- Document the Bioinformatics readiness-card surface and its API-owned boundary
  before provenance and lineage-derived states are added.

## 0.50.0 - 2026-07-09

- Promote the Endpoints workspace into standalone Web primary navigation and
  render registry-backed endpoint inventory cards from the authenticated API.
- Add Yew endpoint-administration controls for endpoint identity, validation
  state, active ObjectStore/governance-domain bindings, dry-run/live
  confirmation, daemon acceptance results, and permission-denied handling.
- Document the browser-side Endpoints workflow for daemon-owned endpoint
  inventory updates.

## 0.49.0 - 2026-07-09

- Add a daemon `upsert_endpoint_inventory` request/response for administrator
  endpoint inventory creation and updates, including registry persistence and
  endpoint-validation administrator job recording.
- Add a standalone authenticated Web API route for sudo-authorized local
  administrators to submit endpoint inventory upserts with dry-run/live
  confirmation gating.
- Map endpoint-validation daemon jobs into Activity and document the daemon-owned
  endpoint inventory administration workflow.

## 0.48.0 - 2026-07-09

- Add a JSON-backed endpoint inventory registry at
  `/opt/dasobjectstore/endpoints.json`, with `DASOBJECTSTORE_ENDPOINTS_PATH`
  override support.
- Connect the Endpoints workspace and Activity endpoint-validation tasks to the
  shared registry-backed inventory source.
- Surface missing, unreadable, and invalid endpoint registry states as explicit
  Web warnings instead of silently returning an empty fixture inventory.

## 0.47.0 - 2026-07-09

- Add a metadata reader for live pool repair Activity state from SSD
  `live.sqlite`, including `Repairing` and `Degraded` pool events.
- Render live repair metadata as Web Activity task rows with operator warnings
  for blocked write/repair review states.
- Add Activity task mapping for endpoint-validation states from the shared
  endpoint inventory contract and document the remaining persistent endpoint
  registry gap.

## 0.46.0 - 2026-07-09

- Connect the Web Activity workspace API to live SSD ingest queue metadata,
  including queued, active, complete, failed, and cancelled ingest rows.
- Derive Activity destage summaries from live ingest queue rows so HDD
  settlement state is visible without browser-side storage mutation.
- Document Activity source warnings for unavailable daemon job and ingest queue
  metadata feeds.

## 0.45.0 - 2026-07-09

- Add a transport-neutral daemon `job_list` request/response and typed client
  method backed by the persistent administrator job registry.
- Connect the Web Activity workspace API to live daemon administrator jobs,
  mapping enclosure preparation, ObjectStore creation, local administration,
  service, ingest, and repair-oriented job kinds into Activity task rows.
- Preserve Activity rendering when the daemon socket is unavailable by returning
  the category view with an explicit daemon-activity warning.

## 0.44.0 - 2026-07-09

- Promote Activity into the primary Web navigation and render daemon activity
  categories, ingest/destage queue summaries, active task rows, warnings, and
  empty states from the shared Activity workspace API.
- Extend the Activity workspace contract with administrator, enclosure
  preparation, ObjectStore/SubObject creation, ingest, destage, repair, and
  endpoint-validation categories.
- Add Web/API regression coverage for Activity response decoding, route
  construction, navigation, and category-state summaries.

## 0.43.0 - 2026-07-09

- Add Users/Groups Web forms for daemon-backed local group creation and local
  user-to-group assignment, with dry-run preview, exact confirmation phrase,
  accepted-result rendering, and error display.
- Add typed frontend API requests and responses for the existing standalone
  local group administration routes.
- Add Web regression coverage for local group admin payload decoding and
  form readiness/confirmation gates.

## 0.42.0 - 2026-07-08

- Promote Users/Groups into the primary Web navigation for standalone
  local-user appliances while keeping Synoptikon/Monas integrated hosts
  host-authority gated.
- Add a read-only Users/Groups Web page backed by the existing authenticated
  workspace route, showing host mode, current OS authority, product-local
  users, local groups, writer groups, administrator readiness, and warnings.
- Add Web regression coverage for host-aware navigation, Users/Groups API path
  construction, payload decoding, and summary card derivation.

## 0.41.0 - 2026-07-08

- Project Web-submitted ObjectStore creation requests into the same typed store
  service definition used by CLI registry paths, and reject unsupported or
  invalid store policy combinations before daemon submission.
- Add Web/API regression coverage proving ObjectStore creation forwards the
  expected registry/domain shape and rejects invalid policy vocabulary.
- Add Web action-plan regression coverage proving SubObject creation matches the
  CLI SubObject registry definition shape.

## 0.40.0 - 2026-07-08

- Add an explicit existing-data acknowledgement gate to enclosure preparation
  requests so destructive DAS preparation cannot be submitted through the Web,
  daemon API, or CLI action-plan path without acknowledging that selected media
  may already contain data.
- Add ``disk prepare-das --acknowledge-existing-data`` and include it in Web
  action-plan output for confirmed enclosure preparation.
- Add regression tests for daemon validation, standalone Web risk gates, GUI
  action planning, and Enclosures wizard retry/cancellation state preservation.

## 0.39.0 - 2026-07-08

- Add a Web SubObject creation workflow on the ObjectStores page with parent
  ObjectStore selection, nested SubObject parent entry, SSD-root review,
  object-type inheritance/override, S3 routing mode, and registry prefix
  preview.
- Extend the GUI action-plan request contract with SubObject review policy
  fields and validate object type plus S3 routing before returning a
  ``subobject_create`` plan.
- Add GUI API and Web regression coverage for SubObject planning with review
  policy fields, invalid policy rejection, and browser registry preview text.

## 0.38.0 - 2026-07-08

- Add a Web ObjectStore configuration workflow for existing stores, including
  store selection, redundancy, writer group, public/writeable policy,
  retention, capacity behavior, export mode, store class, and SSD-root review.
- Add a distinct ``store_configure`` GUI action-plan contract with conservative
  validation for store class, copy count, retention, capacity behavior, and
  export mode before administrators can review policy changes.
- Add GUI API and Web regression coverage for ObjectStore configuration action
  catalog entries, route planning, invalid policy rejection, and browser review
  summaries.

## 0.37.0 - 2026-07-08

- Add a transport-neutral daemon ObjectStore creation command, validation
  contract, typed client method, request-handler dispatch, and persisted
  administrator job kind.
- Convert the Web ObjectStore creation card from plan-only review to an
  administrator-gated daemon submission workflow with exact confirmation
  phrase, accepted job metadata, and audit context.
- Add daemon, GUI API, and Web regression coverage for ObjectStore creation
  validation, command routing, confirmation gating, request forwarding, and
  browser route contracts.

## 0.36.0 - 2026-07-08

- Add browser-side ObjectStore creation controls for store identity, writer
  group, enclosure anchor, object type, redundancy, public/writeable flags,
  store class, capacity behavior, retention, S3/export mode, bucket, and SSD
  root.
- Wire the ObjectStore creation form to the existing GUI action-plan endpoint
  so administrators can review the generated `store create` plan before the
  daemon submission workflow is added.
- Add Web regression coverage for ObjectStore bucket normalization, required
  planning fields, and policy-review summaries.

## 0.35.0 - 2026-07-08

- Render live daemon administrator job status in the Enclosures preparation
  wizard after a confirmed enclosure-preparation submission.
- Add Web wizard controls for manual status refresh, cancellation requests, and
  retry reset while preserving selected enclosure media.
- Add progress-state helpers and regression tests for daemon job terminal
  states, percentage display, and byte/unit progress text.

## 0.34.0 - 2026-07-08

- Add a daemon-owned file-backed administrator job registry under the daemon
  state directory for persisted job status and cancellation state.
- Wire the packaged daemon to record accepted administrator jobs and serve
  generic job status/cancellation from the registry.
- Record accepted service, enclosure-preparation, and local group
  administration jobs as completed daemon job summaries until asynchronous job
  execution is introduced.
- Add regression coverage for registry persistence, cancellation semantics, and
  request-handler status/cancel integration.

## 0.33.0 - 2026-07-08

- Add transport-neutral daemon commands and typed client methods for generic
  administrator job status and cancellation.
- Expose standalone authenticated Web routes for administrator job status and
  cancellation so enclosure preparation progress can be polled through a
  daemon-owned boundary.
- Add Web and daemon regression coverage for administrator job command names,
  typed client forwarding, local administrator gating, blank cancel-reason
  rejection, status forwarding, and cancellation forwarding.

## 0.32.0 - 2026-07-08

- Add authenticated standalone Web submission for Enclosures preparation at
  ``/api/v1/workspaces/enclosures/prepare``, gated by local session and
  sudo-derived administrator authority.
- Wire the Enclosures preparation wizard to submit confirmed daemon jobs and
  display accepted job metadata or clear daemon failure messages.
- Add Web risk-gate coverage for missing sessions, non-admin users, unsupported
  empty HDD selections, missing destructive format allowance, daemon submission
  failures, and successful daemon-client forwarding.

## 0.31.0 - 2026-07-08

- Add transport-neutral daemon DTOs for Web-submitted enclosure preparation,
  including SSD/HDD media, mount root, filesystem, owner, administrator actor,
  destructive format allowance, and the required confirmation marker.
- Add typed ``DaemonClient::prepare_enclosure`` support plus request-handler
  dispatch coverage so Web administrator workflows can submit through the daemon
  boundary instead of mutating devices directly.
- Add validation coverage for absolute device paths, duplicate HDD devices,
  safe local names, format allowance, and the exact ``confirm prepare das``
  marker.

## 0.30.0 - 2026-07-08

- Add a Web Enclosures preparation wizard that selects detected SSD/HDD media,
  reviews destructive formatting risk, requires the ``confirm prepare das``
  phrase, and requests a daemon-owned preparation plan.
- Add the ``enclosure_prepare`` GUI action plan contract with server-side
  validation for SSD device, HDD devices, explicit format allowance, and the
  destructive confirmation phrase.
- Document the current preparation-plan boundary while leaving daemon job
  submission and progress rendering as the next administrator workflow slice.

## 0.29.1 - 2026-07-08

- Clarify the Web interface documentation for live-data dashboard behavior,
  canonical navigation surfaces, placeholder removal, daemon-owned mutation
  boundaries, and the shared Mnemosyne footer standard.

## 0.29.0 - 2026-07-08

- Add a Trunk-backed Playwright screenshot regression harness for login, Home,
  Enclosures, ObjectStores, and Bioinformatics pages at desktop and mobile
  widths.
- Add `make web-screenshots` to build the real WebAssembly app, serve mocked
  authenticated API payloads, capture screenshot artifacts, and fail on missing
  footer/navigation or major layout overlaps.
- Document the Web screenshot regression workflow and artifact location.

## 0.28.0 - 2026-07-08

- Add a reusable Web `DasObjectStoreFooter` component with Mnemosyne product
  footer wording, version display, monospaced dark styling, 2026 attribution,
  and `https://mnemosyne.co.uk` link.
- Apply the shared footer to the login and authenticated Web console surfaces,
  replacing separate hard-coded footer fragments.
- Add footer CSS tokens and regression coverage for the required app states.

## 0.27.0 - 2026-07-08

- Reconcile the Web console navigation boundary so legacy Stores and
  Users/Groups routes remain compatibility API helpers without standalone Yew
  holder components.
- Add regression coverage proving primary navigation uses the redesigned Home,
  Enclosures, ObjectStores, and Bioinformatics routes rather than legacy holder
  routes.
- Document the canonical Web console surfaces and the compatibility status of
  legacy Stores and Users/Groups workspace routes.

## 0.26.0 - 2026-07-08

- Add a server-side DASObjectStore groups registry reader for
  `/opt/dasobjectstore/groups.json`, with explicit missing, unreadable, and
  invalid-registry warning states.
- Expose managed writer groups and current-user membership through the
  authenticated Users/Groups workspace payload.
- Add ObjectStore writer-policy readiness to Web dashboard cards so stores show
  whether their writer group is known and whether current-user membership is
  confirmed.

## 0.25.0 - 2026-07-08

- Replace the Web ObjectStores dashboard bootstrap fixture route with a live
  registry-backed aggregator.
- Populate ObjectStore cards from the system store registry and live SQLite
  usage metadata, including writer group, object type, copy count, used
  capacity, object count, S3/export state, warnings, and last-ingest time.
- Document the ObjectStores page live-data sources and usage-warning behavior.

## 0.24.0 - 2026-07-08

- Add a live Web Enclosures `Add enclosure` affordance payload that reports
  administrator capability, supported DAS discovery, daemon readiness, disabled
  reasons, and the next operator step.
- Replace the static Yew `Add enclosure` card with enabled/disabled rendering
  driven by the live dashboard payload.
- Document the Enclosures page readiness gate and daemon-owned administrator
  workflow boundary.

## 0.23.0 - 2026-07-08

- Extend Web enclosure slot payloads with role, mount path, device path,
  filesystem, SMART warning count, and daemon-managed action availability.
- Replace the selected-enclosure slot rows with compact drive cards for SSD and
  HDD members in the Yew detail panel.

## 0.22.0 - 2026-07-08

- Replace the Web Enclosures dashboard bootstrap fixture route with a live
  managed-root aggregator that reports SSD/HDD root membership, capacity,
  mounted drive counts, inferred QNAP TL-D800C identity for `qnap-*` managed
  disks, and initial slot detail payloads.
- Add Web API regression coverage proving the Enclosures dashboard no longer
  reports the old pending fixture warning.

## 0.21.0 - 2026-07-08

- Replace the Web Home dashboard bootstrap fixture route with a live API
  aggregator for managed SSD/HDD roots, capacity, drive counts, store registry
  cards, Linux memory pressure, optional SMART warnings, and optional seven-day
  throughput telemetry.
- Add Web API regression coverage proving the Home dashboard no longer reports
  the old bootstrap "Inventory pending" state.

## 0.20.1 - 2026-07-08

- Require formal ``gnostikon-workflow-control``/Grammateus rendering for
  ``dasobjectstore performance-test`` PDF reports instead of emitting degraded
  pandoc or built-in fallback PDFs.
- Add ``dasobjectstore performance-report`` to rebuild branded Mnemosyne PDF
  reports, chart SVGs, metadata, and provenance QR payloads from existing
  performance-test JSON artifacts.
- Expand the DASObjectStore performance report metadata envelope to include the
  canonical document identifier, test identifier, version/state, device,
  operator, timestamp, run ID, test status, operator signature, and
  cryptographic signature fields.

## 0.20.0 - 2026-07-08

- Add ``dasobjectstore performance-test --file_order`` with ``fifo``,
  ``size_asc``, ``size_desc``, ``time_asc``, and ``time_desc`` upload order
  policies; ``size_desc`` is now the default benchmark order.
- Allow repeated or comma-delimited file-order sweeps so one benchmark run can
  compare FIFO and largest-first landing against the same scenario matrix.
- Record file orders in performance-test reproduction payloads, JSON scenario
  rows, tidy plot data, authoritative recommendations, and PDF reports.

## 0.19.2 - 2026-07-08

- Keep ``performance-test --tui`` responsive during large HDD landing by
  emitting time-cadenced copy progress and heartbeat updates while final
  ``sync_all()`` settlement is in progress.
- Label active HDD landing rows as copying or settling instead of leaving
  large-file transfers at ``pending`` until the next byte threshold is reached.
- Add CLI regression coverage for active HDD landing state text and split-copy
  settling progress events.

## 0.19.1 - 2026-07-08

- Replace generic Home attention copy with operator cards derived from the
  daemon Home payload for drive health, ingest pressure, destage backlog,
  capacity pressure, memory stress, DAS enclosure warnings, SMART warnings,
  ObjectStore/service readiness, and empty inventory states.
- Extend the Home dashboard Web contract with backward-compatible optional
  ingest and destage queue summaries.
- Add Web regression coverage for Home attention-card signal mapping and clear
  all-good copy.

## 0.19.0 - 2026-07-08

- Add a shared Yew API page loading model for the redesigned Web console
  covering loading, success, empty, permission-denied, transport-error, and
  stale-data states.
- Wire the Bioinformatics page to fetch the daemon-backed product workspace
  payload instead of rendering a static placeholder card.
- Add Web tests for the shared loading-state contract and Bioinformatics
  workspace response decoding.

## 0.18.2 - 2026-07-08

- Remove fixture fallback helper APIs from the redesigned Yew Web console and
  stop rendering synthetic zero-valued Home metrics while authenticated pages
  wait for live daemon dashboard payloads.

## 0.18.1 - 2026-07-08

- Fix ``dasobjectstore performance-test`` direct-to-HDD scenarios so TUI runs
  continuously render queue state, active HDD landing rows, and live HDD write
  rates instead of appearing idle until the scenario completes.

## 0.18.0 - 2026-07-08

- Add per-second Linux block-device IO sampling to ``dasobjectstore
  performance-test`` for the SSD and managed HDD roots used by each scenario.
- Record scenario ``io_samples`` and tidy ``plot_data.io_time_series`` rows in
  the performance JSON artifact for downstream policy analysis and plotting.
- Render per-run IO SVG line charts in the performance report bundle with
  solid write lines and dashed read lines.

## 0.17.0 - 2026-07-08

- Extend the Web ObjectStores dashboard card contract with object type,
  public/private state, and writeable/read-only state.
- Render ObjectStore object type and access state on redesigned Web
  ObjectStores cards.
- Add dashboard serialization and Yew mapping regression coverage for the new
  ObjectStore card fields.

## 0.16.0 - 2026-07-08

- Wire the redesigned Web ObjectStores page to load the authenticated
  ``/products/dasobjectstore/api/v1/dashboard/object-stores`` payload.
- Render ObjectStores loading, empty, permission-denied, and transport-error
  states without using fixture store cards for authenticated pages.
- Add live ObjectStore cards for store class, copy policy, placement,
  capacity, object count, writer group, endpoint mode, last ingest time,
  warning count, and health.

## 0.15.0 - 2026-07-08

- Add ``dasobjectstore performance-test --file_select <random|smaller|larger>``
  for source-folder benchmarks capped with ``--cap``.
- Default capped source-folder sampling to random whole-file selection while
  preserving sorted FIFO execution order for the selected cohort.
- Record the source file-selection policy in reproduction commands, JSON
  artifacts, and performance reports.

## 0.14.0 - 2026-07-08

- Wire the redesigned Web Enclosures page to load the authenticated
  ``/products/dasobjectstore/api/v1/dashboard/enclosures`` payload.
- Render Enclosures loading, empty, permission-denied, and transport-error
  states without using fixture hardware for authenticated pages.
- Add live enclosure cards and detail panels for connection topology, mount
  path, drive counts, capacity, warning counts, enclosure identity, and bay
  membership.

## 0.13.1 - 2026-07-08

- Enforce one active HDD settlement writer per managed HDD in daemon ingest and
  performance-test HDD landing scenarios.
- Select HDD landing workers by projected fractional free space so ingest and
  benchmark placement distribute usage across members without a fixed disk
  preference.
- Keep HDD write concurrency bounded by managed HDD count and add regression
  coverage for active disk reservations.

## 0.13.0 - 2026-07-08

- Wire the redesigned Web Home dashboard to load the daemon-backed
  ``/products/dasobjectstore/api/v1/dashboard/home`` payload after login.
- Render live Home metrics for drive inventory, mounted enclosures, capacity,
  seven-day throughput, memory stress, SMART warnings, and visible
  ObjectStores.
- Replace the Home bootstrapping placeholder with attention cards sourced from
  health, memory, and SMART warning data, with authenticated-session error
  states for dashboard loading failures.

## 0.12.1 - 2026-07-08

- Fix ``ssd-overlap-drain`` performance benchmarking so a full HDD worker
  channel no longer blocks staging the next source file to SSD when the SSD
  residency budget still has capacity.
- Preserve FIFO HDD settlement order with an explicit pending staged-file queue
  while allowing SSD staging and HDD drain to proceed concurrently within the
  safe SSD backlog window.

## 0.12.0 - 2026-07-08

- Add selectable ``dasobjectstore performance-test --scenario`` values so large
  real-world source-folder benchmarks can include only the desired scenario
  classes.
- Add ``--hdd-concurrency`` for explicit HDD worker-count matrices such as
  ``1,3,5`` instead of always sweeping every value through
  ``--max-hdd-concurrency``.
- Record the selected scenario matrix in reproduction metadata, JSON artifacts,
  and PDF reports so authoritative recommendations reflect only measured
  benchmark permutations.

## 0.11.1 - 2026-07-08

- Change generated ``dasobjectstore performance-test`` workloads to create all
  random source files up front under ``--tmp-dir`` before measured SSD/HDD
  benchmark phases begin.
- Remove generated source files on normal completion or cancellation, including
  when ``--keep-temp`` is used for benchmark objectstore inspection.

## 0.11.0 - 2026-07-08

- Add the redesigned Web operator navigation with Home, Enclosures,
  ObjectStores, and Bioinformatics pages after standalone login.
- Add Mnemosyne Biosciences login/footer branding and a top bar with the
  current username and logout control.
- Add Web dashboard API payloads for Home, Enclosures, and ObjectStores,
  including health, drive, capacity, throughput, memory, SMART warning,
  enclosure, object-store, and admin-create metadata.
- Document the redesigned Web operator flows and admin-only daemon submission
  boundaries.

## 0.10.11 - 2026-07-08

- Allow the packaged Web service to execute the root-owned local-auth helper
  with its setuid transition intact by setting `NoNewPrivileges=false`.
- Document and test the systemd setting required for PAM-backed local Web login
  on the standalone appliance.

## 0.10.10 - 2026-07-08

- Add a root-owned local authentication helper for packaged standalone Web UI
  logins so PAM can verify OS-local passwords while the Web service remains
  unprivileged.
- Install and harden the helper under
  `/usr/libexec/dasobjectstore/dasobjectstore-local-auth-helper` with
  `root:dasobjectstore` ownership and `4750` mode during Debian and RPM package
  configuration.
- Document the packaged local-auth helper and extend package asset regression
  coverage for the helper binary and permissions.

## 0.10.9 - 2026-07-08

- Correct performance benchmark rate attribution so SSD read rates are measured
  only while SSD bytes are actively read during HDD drain work.
- Charge HDD destination write rates to active `write_all()` work plus final
  file settlement, without blending in unrelated source-read or idle elapsed
  time.
- Add regression coverage for idle-rate stability, sync-only HDD settlement
  accounting, split copy progress attribution, and SSD-read report rollups.

## 0.10.8 - 2026-07-08

- Document native PAM/libclang packaging prerequisites in the generated Debian
  control metadata and RPM spec.
- Add Debian/RPM build preflight checks that report the required PAM/libclang
  build packages before native Rust compilation starts.

## 0.10.7 - 2026-07-08

- Authenticate standalone Web UI logins against OS-local users through PAM
  instead of requiring users to exist first in the DASObjectStore session
  registry.
- Keep `/opt/dasobjectstore/users.json` as a browser-session token registry and
  auto-create a session record after successful OS password authentication.
- Package a named `/etc/pam.d/dasobjectstore` PAM service and add Debian/RPM
  package regression coverage for the PAM asset and runtime dependencies.

## 0.10.6 - 2026-07-08

- Redirect Trunk build logs to stderr during Web UI asset preparation so Debian
  and RPM package scripts capture only the generated web dist path on stdout.

## 0.10.5 - 2026-07-08

- Fix package asset validation for required strings that begin with hyphens,
  ensuring the strict Web UI packaging checks run correctly on Debian/RPM
  builders.

## 0.10.4 - 2026-07-08

- Make packaged Web UI asset preparation fail loudly when Trunk or the
  `wasm32-unknown-unknown` target is missing instead of silently installing the
  developer placeholder page.
- Force `make web`, `make deb`, and `make rpm` to build and validate real
  WebAssembly, JavaScript, and HTML assets for the operator interface.
- Keep the placeholder Web page behind an explicit
  `prepare-web-dist.sh --allow-fallback` developer escape hatch only.

## 0.10.3 - 2026-07-08

- Move performance-test SSD file settlement onto a bounded background
  `sync_all()` worker so the next SSD staging write can begin after the byte
  stream completes instead of waiting for per-file filesystem durability.
- Keep final-media HDD benchmark writes on the durable `sync_all()` path so
  reported HDD landing rates still include settlement to disk.
- Add a regression test proving SSD staging does not call `sync_all()` on the
  foreground upload path while the background settler still flushes the staged
  file.

## 0.10.2 - 2026-07-08

- Show per-active-file HDD landing rates in the performance-test TUI so each
  concurrent transfer reports its own throughput alongside copied bytes.
- Grow the HDD Landing pane to fit the active transfer set used by typical DAS
  concurrency tests and summarize only when more active transfers remain.
- Remove completed staged-drain transfers from the active HDD landing map and
  keep their byte counters updated while copies progress.

## 0.10.1 - 2026-07-08

- Capture SHA-256 checksums inline during normal source-to-SSD ingest instead
  of re-reading the staged SSD payload in the flush worker.
- Validate HDD settlement and direct-to-HDD copy checksums from the active copy
  stream, avoiding an immediate full destination readback after writing.
- Keep explicit destination rehash support available for audit and repair
  workflows where a second read is intentionally requested.

## 0.10.0 - 2026-07-08

- Add an authenticated standalone DASObjectStore Web UI landing page modeled on
  the Mnematikon connection surface, with local login, stored session recovery,
  session-token verification, and logout.
- Extend `/opt/dasobjectstore/config.json` with an explicit
  `authentication.authority` setting. Packaged standalone appliances default to
  `local_user`; `synoptikon` and `monas` remain integrated host-authority modes.
- Wire `dasobjectstore-server` through the auth-aware GUI router so standalone
  deployments expose `/api/login`, `/api/session`, and `/api/logout` under the
  product mount when local authentication is configured.

## 0.9.4 - 2026-07-08

- Improve the performance-test TUI by separating workload, active HDD landing,
  rates, scenario details, and artifacts into distinct panels.
- Show active HDD landing file/copy details, including target disk, landed
  bytes, total file size, and relative path.
- Report per-disk HDD write rates only for disks with active writes; completed
  historical per-disk averages remain in the PDF/JSON report rather than the
  live TUI active-rate row.

## 0.9.3 - 2026-07-08

- Make SSD-backed performance-test scenarios capacity-aware. ``ssd-only`` now
  writes a measured SSD-resident batch sequentially, then reads that batch back
  sequentially before continuing; ``ssd-stage-then-drain`` stages and drains
  measured resident batches; and ``ssd-overlap-drain`` applies SSD-residency
  backpressure while HDD workers remove staged files as copies complete.
- Update performance-test TUI/report wording so SSD residency bounds reflect
  measured available SSD capacity instead of assuming the complete selected
  dataset fits on SSD.

## 0.9.2 - 2026-07-08

- Split daemon file ingest into a bounded SSD pipeline by default: source
  writes land staged payload bytes on SSD, a bounded side worker syncs and
  calculates the staged checksum, and only synced/checksummed files are queued
  for HDD settlement. This keeps ingress of the next file from blocking on the
  previous file's SSD sync or SHA-256 calculation.
- Add explicit ``ssd-flush`` and checksum-capture progress telemetry so upload
  TUI sessions show why a staged file is not yet eligible for HDD migration.

## 0.9.1 - 2026-07-08

- Remove wasteful per-file SSD readback from ``ssd-stage-then-drain`` and
  ``ssd-overlap-drain`` performance-test staging. SSD read throughput for
  SSD-to-HDD routes is now derived from actual drain copy work instead of a
  synthetic read immediately after each SSD write.

## 0.9.0 - 2026-07-08

- Add packaged standalone Web UI/API service startup with
  ``dasobjectstore-server`` enabled by default through systemd.
- Install ``/opt/dasobjectstore/config.json`` with appliance defaults,
  including ``0.0.0.0:8448`` for the standalone HTTPS listener and TLS asset
  paths under ``/opt/dasobjectstore/tls``.
- Add top-level ``dasobjectstore status`` to report daemon, Web UI, and
  S3-compatible object-service endpoints, including configured ports and
  listener activity.
- Add ``make web`` and route Debian/RPM package builds through packaged Web UI
  asset preparation so the standalone interface is installed with the service.

## 0.8.1 - 2026-07-08

- Keep performance-test TUI SSD write and read rates populated with live
  phase-average values during active file writes and SSD readback instead of
  leaving fields as pending until a scenario completes.
- Show live HDD drain progress while staged and overlapping SSD/HDD benchmark
  routes are settling data, including drained, draining, queued, and pending
  copy-job counts plus interim aggregate HDD write rate.

## 0.8.0 - 2026-07-08

- Add ``dasobjectstore performance-test --redundancy <1|2|3>`` so benchmark
  runs can model one, two, or three physical HDD copies per logical source
  file while keeping the HDD write-worker pool bounded by the requested
  concurrency.
- Teach performance-test HDD scenarios to land redundant copies on distinct
  disks when enough managed HDD members are present, record physical HDD write
  volume and operation counts, and expose bounded FIFO queue capacity in the
  recommendation JSON.
- Add tidy ``plot_data`` rows to performance-test JSON artifacts for
  Grammateus/floundeR bar charts covering strategy landing rate, elapsed time,
  HDD write volume, HDD write operations, and per-disk HDD write rate.

## 0.7.1 - 2026-07-08

- Split performance-test SSD/HDD benchmarking into explicit
  ``ssd-stage-then-drain`` and ``ssd-overlap-drain`` routes so separated
  staging/drain behavior can be compared against real-world overlapping SSD
  ingest and HDD settlement.
- Add overlap evidence to performance-test report and JSON rows, recording
  whether HDD drainage started before all selected files finished SSD staging.
- Expand the performance-test TUI workload panel with separate SSD write,
  SSD read, aggregate HDD write, and per-disk HDD write rate fields.

## 0.7.0 - 2026-07-08

- Add ``dasobjectstore performance-test --cap <SIZE>`` for source-folder
  workloads so large extant datasets can be benchmarked as a deterministic FIFO
  prefix without staging the entire tree.
- Expand the performance-test TUI with scenario objective and SSD residency
  bounds so operators can distinguish SSD-only, SSD-first FIFO drain, and
  direct-to-HDD scenarios during long runs.
- Record source cap and discovered source totals in performance-test
  reproduction metadata and recommendation JSON artifacts.

## 0.6.0 - 2026-07-08

- Add ``dasobjectstore performance-test --authoritative`` to persist the
  benchmark recommendation under the daemon state directory for use after the
  next daemon restart.
- Teach daemon file ingest to load the authoritative performance policy and use
  the benchmark-selected HDD settlement worker count while keeping remote and
  external-disk ingress SSD-first.

## 0.5.0 - 2026-07-08

- Add remote-only packaging targets, ``make remote-deb`` and
  ``make remote-rpm``, for distributing the standalone
  ``dasobjectstore-remote`` upload client without installing the appliance
  daemon or managed storage service assets.

## 0.4.6 - 2026-07-08

- Render performance-test TUI snapshots through ratatui's in-memory backend and
  write the composed screen directly, avoiding crossterm cursor-position probes
  in wrapped or scripted terminal sessions.

## 0.4.5 - 2026-07-08

- Replace the performance-test TUI terminal-size fallback with direct Unix
  window-size detection so wrapped terminal sessions do not trigger
  cursor-position probe failures.

## 0.4.4 - 2026-07-08

- Make the performance-test TUI viewport robust when terminal size probing is
  unavailable, while still using the available full terminal dimensions in
  normal interactive shells.

## 0.4.3 - 2026-07-08

- Make the `performance-test --tui` dashboard use the full terminal viewport
  instead of a fixed-size frame.
- Add live performance-test TUI updates during long SSD write/readback and
  SSD-pipeline staging operations so the active phase, file, bytes, and current
  operation rate are visible while work is running.

## 0.4.2 - 2026-07-08

- Make `performance-test --report` PDF-only, requiring a `.pdf` path and using
  temporary Markdown only as an internal renderer source that is removed after
  PDF generation.
- Update performance-test examples, TUI labels, and recommendation JSON
  artifacts so the PDF is the only human report artifact.

## 0.4.1 - 2026-07-08

- Keep `performance-test --tui` rendering isolated from benchmark progress log
  lines so ratatui frames are not corrupted by per-file or shell-style output.
- Make performance-test generated writes, source copies, and readback checks
  Ctrl-C aware at chunk granularity so cancellation stops large-file work
  promptly and lets temporary benchmark roots be cleaned.
- Close benchmark worker queues and join HDD worker threads before returning
  cancellation errors, avoiding detached workers after Ctrl-C.

## 0.4.0 - 2026-07-08

- Add the standalone `dasobjectstore-remote` CLI for remote computers to list
  accessible S3-backed object stores and upload files or folders through the
  DASObjectStore object-service endpoint.
- Support remote client configuration, AWS profile based credentials, and
  Mneion, Synoptikon, or local-password credential-helper flows with password
  capture that does not echo to the terminal.
- Package `dasobjectstore-remote` in DEB/RPM artifacts and document remote
  client setup, object-store listing, uploads, and the credential-helper
  contract.

## 0.3.8 - 2026-07-08

- Allow `dasobjectstore performance-test` to benchmark extant source folders via
  `--source`, preserving recursive relative paths and FIFO source order while
  testing SSD-only, SSD-first HDD drain, and direct-to-HDD landing strategies.
- Record workload provenance, optional source path, and total source bytes in
  the performance recommendation JSON so future ingress planning can distinguish
  generated benchmarks from real dataset benchmarks.
- Ensure the temporary benchmark objectstore cleanup guard is active for
  completion, command errors, and Ctrl-C cancellation after the active file
  operation returns.

## 0.3.7 - 2026-07-08

- Add operator-facing `performance-test` CLI surface for embedded TUI rendering
  and optional JSON benchmark artifacts, and document administrative runs up to
  `--max-hdd-concurrency 5`.
- Rework `performance-test` as an administrative, scenario-based benchmark
  covering SSD-only landing, SSD-first FIFO HDD drainage, and direct-to-HDD
  landing without writing the same logical file to every disk for a primary
  measurement.
- Emit `dasobjectstore.performance_test.recommendation.v1` JSON so future
  ingress planning can consume the recommended strategy, HDD concurrency, and
  per-disk assigned byte/rate measurements.

## 0.3.6 - 2026-07-08

- Prefer `grammateus_markdown_pdf` for `dasobjectstore performance-test` PDF
  artifacts when it is available, using the standardized
  `dasobjectstore-performance` report template with mandatory Mnemosyne
  metadata, QR provenance payload, and signature fields.
- Retain `pandoc` and the built-in fallback PDF renderer so benchmark execution
  still completes on hosts without an external report renderer.

## 0.3.5 - 2026-07-08

- Add `dasobjectstore performance-test` for generated-file SSD write/read and
  concurrent HDD settlement benchmarking with Markdown, QR, and PDF report
  artifacts.
- Add report contracts and templates for Mnemosyne Biosciences branded,
  reproducible ingest performance evidence.

## 0.3.4 - 2026-07-07

- Pipeline folder ingest so source-to-SSD staging can run concurrently with
  FIFO HDD settlement, bounded by a small staged-object queue to protect SSD
  capacity.
- Surface concurrent SSD/HDD worker activity, HDD queue depth, and SSD pressure
  in upload progress telemetry and the embedded `--tui` view.
- Pause source ingress under high or critical SSD pressure while queued HDD
  settlement drains.

## 0.3.3 - 2026-07-07

- Distinguish logical source data size from replicated SSD/HDD work in ingest
  progress events and the embedded upload TUI, so `Data` matches the source
  dataset while `Work` reports the full storage pipeline IO.

## 0.3.2 - 2026-07-07

- Keep upload rate information visible in `dasobjectstore ingest files --tui`
  by rendering current and average transfer rate on the visible transfer row.

## 0.3.1 - 2026-07-07

- Make `dasobjectstore store contents` tolerate older or empty live SQLite
  metadata files without contents tables by rendering an empty contents snapshot
  instead of failing with a missing-table error.

## 0.3.0 - 2026-07-07

- Add `dasobjectstore store contents` to inspect logical object-store contents
  from live metadata with du-style aggregate sizes, tree output, JSON output,
  depth limits, and regex filtering.

## 0.2.0 - 2026-07-07

- Add a top-level Makefile with standard build, test, check, clean, DEB, RPM,
  and combined package targets for Ubuntu and AlmaLinux development.
- Add native RPM package generation through `packaging/rpm/build-rpm.sh`,
  reusing the shared Linux daemon service, sysusers, tmpfiles, and packaged
  runtime configuration assets.
- Skip hidden files and hidden directories during folder ingest so transient
  dotfiles in source trees do not abort daemon-backed uploads.

## 0.1.12 - 2026-07-07

- Keep `dasobjectstore ingest queue` read-only for normal users; older live
  SQLite files without `ingest_jobs` now render an empty queue instead of
  attempting schema repair against service-owned metadata.

## 0.1.11 - 2026-07-07

- Keep `dasobjectstored` running when an upload client disconnects during
  streaming progress or final response delivery; broken client pipes are now
  handled as per-client disconnects rather than daemon-fatal errors.
- Render Ctrl-C upload interruption once as a clean cancellation in the
  embedded upload TUI.
- Remove temporary SSD ingest job roots after verified HDD settlement as well
  as after cancelled or failed object puts, preventing settled uploads from
  filling the SSD staging area.
- Apply additive live SQLite schema repair before draining ingest queues so
  older live metadata files gain the `ingest_jobs` table on mutating paths.

## 0.1.10 - 2026-07-07

- Render upload TUI byte counters with binary size units such as MiB, GiB, and
  TiB instead of raw byte integers.
- Show current and average upload speed in the embedded upload TUI using binary
  rate units such as MiB/s.

## 0.1.9 - 2026-07-07

- Detect QNAP TL-D800C enclosures from Linux udev parent hub topology when the
  per-disk block devices only expose the individual drive and ASMedia bridge.
- Group TL-D800C members by the upstream QNAP USB hub path so downstream hub
  branches such as `5.3.*` and `5.4.*` are treated as one physical enclosure
  while other host USB ports remain separate.
- Require production `store create` to map managed HDDs to a supported,
  identifiable DAS enclosure. Initially supported: QNAP TL-D800C.

## 0.1.8 - 2026-07-07

- Detect QNAP TL-D800C USB DAS enclosures on Linux through udev metadata and
  group physically associated disks by their shared USB enclosure path.
- Show enclosure vendor, product, and bridge hints in pretty probe output.

## 0.1.7 - 2026-07-07

- Repair managed SSD/HDD root ownership and modes during package install or
  upgrade so existing object directories remain writable by `dasobjectstored`.
- Prepare Linux source ACLs before daemon-backed file ingest so the service can
  traverse private user home directories and read the selected import tree.

## 0.1.6 - 2026-07-07

- Remove the public `--live-sqlite-path` requirement from `store drain`; the
  store name now resolves live metadata from the managed SSD root.
- Scope `ingest queue` by store name and add pretty output by default, with
  JSON still available through `--json`.
- Add `ingest drain-queue` to cancel active queued ingest jobs for a store with
  administrative confirmation while preserving queue rows for auditability.

## 0.1.5 - 2026-07-07

- Fix Linux package builds for the upload Ctrl-C handler by initializing
  `sigaction` portably across libc targets.

## 0.1.4 - 2026-07-07

- Replace the embedded upload TUI renderer with Ratatui/Crossterm to reduce
  screen jitter during long-running ingest operations.
- Add upload heartbeat rendering so elapsed time continues to advance while the
  daemon is between progress frames.
- Propagate Ctrl-C from `dasobjectstore ingest files --tui` to the daemon as a
  cancellation signal and remove active partial SSD ingest job roots and partial
  HDD destination files.
- Extend daemon ingest progress events with per-stage byte counters and clearer
  SSD-settling/HDD-migration status for the upload TUI.

## 0.1.3 - 2026-07-07

- Ensure package upgrades grant the `dasobjectstore` daemon group read access to
  JSON configuration and registry files under `/etc/dasobjectstore`, so
  daemon-owned file ingest can read store definitions.

## 0.1.2 - 2026-07-07

- Wire `dasobjectstored` to handle `SubmitIngestFiles` requests by resolving
  store/SubObject endpoints, discovering managed HDD roots, staging source files
  through the SSD, and writing verified HDD copies.
- Add `dasobjectstore ingest files --tui` as an embedded upload view driven by
  daemon progress events while file ingest runs.
- Remove the standalone `dasobjectstore-tui` command surface and packaging path;
  terminal graphics are embedded niceties for long-running CLI actions.
- Relax the packaged systemd service to `ProtectHome=read-only`, allowing the
  daemon to read user-provided source paths when Linux filesystem permissions
  allow it.
- Surface daemon API error responses directly in the client, so unwired daemon
  commands report their daemon error code and message instead of a generic
  unexpected-response error.
- Corrected `TODO.md` entries that incorrectly marked production daemon ingest
  dispatch and peer-credential authorization as complete.

## 0.1.1 - 2026-07-07

- Established the first maintained semantic version for the Rust workspace,
  CLI, daemon, GUI/API, Mnemosyne adapter, object-service, platform, metadata,
  and TUI crates.
- Updated packaged/product metadata to advertise `0.1.1` instead of the
  pre-release placeholder `0.0.0`.
- Documented the release discipline in `AGENTS.md` and the versioning policy.
