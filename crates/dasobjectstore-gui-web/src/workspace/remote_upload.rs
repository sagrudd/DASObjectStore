#[cfg(target_arch = "wasm32")]
use super::*;
#[cfg(all(test, not(target_arch = "wasm32")))]
use crate::api::RemoteUploadObjectStoreResponse;
#[cfg(target_arch = "wasm32")]
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PreviewRoute {
    api_path: String,
    store_id: String,
    generation: u64,
    alive: bool,
}

impl PreviewRoute {
    fn new(api_path: String, store_id: String) -> Self {
        Self {
            api_path,
            store_id,
            generation: 0,
            alive: true,
        }
    }

    fn observe(&mut self, api_path: &str, store_id: &str) -> Self {
        if self.api_path != api_path || self.store_id != store_id {
            self.generation = self
                .generation
                .checked_add(1)
                .expect("preview route generation");
            self.api_path = api_path.to_owned();
            self.store_id = store_id.to_owned();
        }
        self.clone()
    }

    fn deactivate(&mut self) {
        self.alive = false;
    }

    fn is_current(&self, observed: &Self) -> bool {
        self.alive && self == observed
    }
}

pub(super) struct PreviewValue<T> {
    route: PreviewRoute,
    value: T,
}

impl<T> PreviewValue<T> {
    fn current(&self, active: &PreviewRoute) -> Option<&T> {
        active.is_current(&self.route).then_some(&self.value)
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) type PreviewSelections =
    UseStateHandle<Option<PreviewValue<Vec<RemoteUploadSelectedFile>>>>;
#[cfg(target_arch = "wasm32")]
pub(super) type ActivePreviewRoute = Rc<RefCell<PreviewRoute>>;

#[cfg(target_arch = "wasm32")]
#[function_component(RemoteUploadPage)]
pub fn remote_upload_page(props: &RemoteUploadPageProps) -> Html {
    let api_path =
        super::remote_upload_workspace_api_path(&props.api_base_path, &props.target_store_id);
    let active_route =
        use_mut_ref(|| PreviewRoute::new(api_path.clone(), props.target_store_id.clone()));
    // Bind the generation at render before an older completion can set
    // state; returning to an earlier store is a new route observation.
    let route = active_route
        .borrow_mut()
        .observe(&api_path, &props.target_store_id);
    let remote_upload_state =
        use_state(|| None::<PreviewValue<ApiLoadState<RemoteUploadWorkspaceResponse>>>);
    let selected_files = use_state(|| None::<PreviewValue<Vec<RemoteUploadSelectedFile>>>);

    {
        let active_route = active_route.clone();
        // The shared route also represents this component lifetime. A
        // retained callback must not update state after an unmount, even
        // when its captured route is still the final observed generation.
        use_effect_with((), move |_| move || active_route.borrow_mut().deactivate());
    }

    {
        let active_route = active_route.clone();
        let remote_upload_state = remote_upload_state.clone();
        let selected_files = selected_files.clone();
        use_effect_with(route.clone(), move |observed| {
            let observed = observed.clone();
            // Discard prior browser metadata rather than retarget it.
            if active_route.borrow().is_current(&observed) {
                selected_files.set(None);
            }
            let mounted = Rc::new(Cell::new(true));
            let pending = mounted.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let value = page_load_state_from_result(
                    crate::api::get_remote_upload_workspace(&observed.api_path).await,
                    |view| {
                        view.stores.is_empty().then(|| {
                            view.warnings
                                .first()
                                .map(|warning| warning.message.clone())
                                .unwrap_or_else(|| {
                                    "No ObjectStores are available for remote upload.".to_string()
                                })
                        })
                    },
                );
                if pending.get() && active_route.borrow().is_current(&observed) {
                    remote_upload_state.set(Some(PreviewValue {
                        route: observed,
                        value,
                    }));
                }
            });
            move || mounted.set(false)
        });
    }

    let current_workspace = (&*remote_upload_state)
        .as_ref()
        .and_then(|value| value.current(&route));

    html! {
        <section class="dos-page" data-page="remote-upload" data-api-route={api_path}>
            <PageHeader
                eyebrow="Easyconnect"
                title="Remote Upload"
                summary="Browser-approved ObjectStore selection for paired remote upload agents."
            />
            { render_remote_upload_state(
                current_workspace.unwrap_or(&ApiLoadState::Loading),
                &route,
                active_route,
                selected_files,
            ) }
        </section>
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn render_remote_upload_state(
    state: &ApiLoadState<RemoteUploadWorkspaceResponse>,
    route: &PreviewRoute,
    active_route: ActivePreviewRoute,
    selected_files: PreviewSelections,
) -> Html {
    match state {
        ApiLoadState::Loading => render_remote_upload_state_message(
            "Loading",
            "Loading remote-upload workspace",
            "The Web console is requesting accessible ObjectStores and writer readiness.",
        ),
        ApiLoadState::Success(view) | ApiLoadState::StaleData { value: view, .. } => {
            render_remote_upload_workspace(view, route, active_route, selected_files)
        }
        ApiLoadState::Empty(message) => {
            render_remote_upload_state_message("Inventory", "No remote uploads available", message)
        }
        ApiLoadState::PermissionDenied(message) => render_remote_upload_state_message(
            "Permission denied",
            "Remote upload requires an authenticated easyconnect session",
            message,
        ),
        ApiLoadState::TransportError(message) => render_remote_upload_state_message(
            "Error",
            "Unable to load remote-upload workspace",
            message,
        ),
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn render_remote_upload_workspace(
    view: &RemoteUploadWorkspaceResponse,
    route: &PreviewRoute,
    active_route: ActivePreviewRoute,
    selected_files: PreviewSelections,
) -> Html {
    let ready_count = view
        .stores
        .iter()
        .filter(|store| store.upload_allowed)
        .count();
    let selected_target = selected_writable_store(&view.stores, &route.store_id);
    let heading = selected_target
        .map(|store| format!("Upload to {}", store.display_name))
        .unwrap_or_else(|| "No writable ObjectStore selected".to_string());
    html! {
        <div class="dos-store-grid">
            <section class="dos-card dos-wide-card" data-state="ready">
                <span class="dos-card-label">{ "Current session" }</span>
                <h2>{ heading }</h2>
                <p>{ format!("{} store(s) are ready for upload by {}. Upload execution remains delegated to the paired dasobjectstore-remote process.", ready_count, view.actor.username) }</p>
                <div class="dos-card-row">
                    <span class="dos-status-pill">{ if view.actor.sudo_administrator { "administrator" } else { "standard user" } }</span>
                    <span class="dos-status-pill">{ format!("{} group(s)", view.actor.groups.len()) }</span>
                </div>
            </section>
            { for view.warnings.iter().map(render_remote_upload_warning) }
            { for view.stores.iter().map(render_remote_upload_store_card) }
            { render_remote_upload_selection_panel(view, selected_target, route, active_route, selected_files) }
        </div>
    }
}

fn selected_writable_store<'a>(
    stores: &'a [RemoteUploadObjectStoreResponse],
    requested_id: &str,
) -> Option<&'a RemoteUploadObjectStoreResponse> {
    stores
        .iter()
        .find(|store| store.upload_allowed && store.store_id == requested_id)
}

#[cfg(target_arch = "wasm32")]
pub(super) fn render_remote_upload_selection_panel(
    view: &RemoteUploadWorkspaceResponse,
    selected_target: Option<&RemoteUploadObjectStoreResponse>,
    route: &PreviewRoute,
    active_route: ActivePreviewRoute,
    selected_files: PreviewSelections,
) -> Html {
    let current_files = (&*selected_files)
        .as_ref()
        .and_then(|selection| selection.current(route))
        .map(Vec::as_slice)
        .unwrap_or_default();
    let summary = RemoteUploadSelectionSummary::from_files(current_files);
    let ready_for_handoff = selected_target.is_some() && summary.file_count > 0;
    let on_file_input = {
        let selected_files = selected_files.clone();
        let active_route = active_route.clone();
        let route = route.clone();
        Callback::from(move |event: Event| {
            if !active_route.borrow().is_current(&route) {
                return;
            }
            let input: HtmlInputElement = event.target_unchecked_into();
            if let Some(files) = input.files() {
                selected_files.set(Some(PreviewValue {
                    route: route.clone(),
                    value: remote_upload_selected_files_from_list(files),
                }));
            }
        })
    };
    let on_drop = {
        let selected_files = selected_files.clone();
        let active_route = active_route.clone();
        let route = route.clone();
        Callback::from(move |event: DragEvent| {
            event.prevent_default();
            if !active_route.borrow().is_current(&route) {
                return;
            }
            if let Some(data_transfer) = event.data_transfer() {
                if let Some(files) = data_transfer.files() {
                    selected_files.set(Some(PreviewValue {
                        route: route.clone(),
                        value: remote_upload_selected_files_from_list(files),
                    }));
                }
            }
        })
    };
    let on_drag_over = Callback::from(|event: DragEvent| event.prevent_default());
    let on_clear = {
        let selected_files = selected_files.clone();
        let route = route.clone();
        Callback::from(move |_| {
            if active_route.borrow().is_current(&route) {
                selected_files.set(None);
            }
        })
    };

    html! {
        <section class="dos-card dos-wide-card dos-remote-upload-panel" data-state={if ready_for_handoff { "ready" } else { "waiting" }}>
            <div class="dos-card-row">
                <div>
                    <span class="dos-card-label">{ "Agent handoff" }</span>
                    <h2>{ "Select files or folders for remote ingress" }</h2>
                </div>
                <span class="dos-status-pill">{ if ready_for_handoff { "ready to confirm" } else { "waiting" } }</span>
            </div>
            <div class="dos-remote-upload-grid">
                { render_remote_upload_target_context(selected_target, &view.ingress_policy) }
                { if selected_target.is_some() { html! {
                    <label key={route.generation.to_string()} class="dos-remote-upload-dropzone" ondrop={on_drop} ondragover={on_drag_over}>
                        <strong>{ "Drop files or folders here" }</strong>
                        <span>{ "The browser records local metadata only; bytes transfer through the paired dasobjectstore-remote agent after confirmation." }</span>
                        <input
                            type="file"
                            multiple=true
                            webkitdirectory=true
                            directory=true
                            onchange={on_file_input}
                        />
                    </label>
                } } else { html! {
                    <p class="dos-empty-state">{ "Select a writable ObjectStore from ObjectStores before choosing files." }</p>
                } } }
            </div>
            { render_remote_upload_selection_summary(&summary, selected_target.map(|store| store.display_name.as_str())) }
            <div class="dos-job-actions">
                <button type="button" onclick={on_clear} disabled={summary.file_count == 0}>{ "Clear selection" }</button>
                <button type="button" disabled=true title="Loopback agent coordination is the next remote-upload task.">
                    { if ready_for_handoff { "Confirm with local agent" } else { "Select a writable store and files" } }
                </button>
            </div>
        </section>
    }
}

#[cfg(target_arch = "wasm32")]
fn render_remote_upload_target_context(
    selected_target: Option<&RemoteUploadObjectStoreResponse>,
    ingress_policy: &RemoteUploadIngressPolicyResponse,
) -> Html {
    let Some(store) = selected_target else {
        return html! { <p class="dos-empty-state">{ "Select a writable ObjectStore from ObjectStores before choosing files." }</p> };
    };
    html! {
        <div class="dos-remote-upload-target-context" data-target-store-id={store.store_id.clone()}>
            <strong>{ format!("Upload to {}", store.display_name) }</strong>
            <span>{ format!("writer group: {} · object type: {}", store.writer_group.as_deref().unwrap_or("not reported"), store.object_type) }</span>
            <span>{ format!("capacity: {} used; {} free", store.capacity.used_tib, store.capacity.free_tib) }</span>
            <span>{ format!("ingress: {} → {}", ingress_policy.paired_agent_ingress_origin, ingress_policy.paired_agent_landing_mode) }</span>
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn render_remote_upload_selection_summary(
    summary: &RemoteUploadSelectionSummary,
    target_name: Option<&str>,
) -> Html {
    let target_name = target_name.unwrap_or("no writable ObjectStore selected");
    html! {
        <div class="dos-remote-upload-summary">
            <div><dt>{ "Target" }</dt><dd>{ target_name.to_string() }</dd></div>
            <div><dt>{ "Files" }</dt><dd>{ summary.file_count }</dd></div>
            <div><dt>{ "Folders" }</dt><dd>{ summary.folder_count }</dd></div>
            <div><dt>{ "Bytes selected" }</dt><dd>{ summary.total_size_label() }</dd></div>
            <div><dt>{ "Largest file" }</dt><dd>{ summary.largest_file_label() }</dd></div>
            <div class="dos-remote-upload-samples">
                <dt>{ "Sample paths" }</dt>
                <dd>
                    { if summary.sample_paths.is_empty() {
                        html! { <span>{ "no browser selection yet" }</span> }
                    } else {
                        html! {
                            <ol>
                                { for summary.sample_paths.iter().map(|path| html! { <li>{ path.clone() }</li> }) }
                            </ol>
                        }
                    } }
                </dd>
            </div>
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn remote_upload_selected_files_from_list(
    files: web_sys::FileList,
) -> Vec<RemoteUploadSelectedFile> {
    (0..files.length())
        .filter_map(|index| files.item(index))
        .map(|file| RemoteUploadSelectedFile {
            display_path: remote_upload_file_display_path(&file),
            size_bytes: file.size() as u64,
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
pub(super) fn remote_upload_file_display_path(file: &File) -> String {
    js_sys::Reflect::get(
        file.as_ref(),
        &wasm_bindgen::JsValue::from_str("webkitRelativePath"),
    )
    .ok()
    .and_then(|value| value.as_string())
    .filter(|path| !path.trim().is_empty())
    .unwrap_or_else(|| file.name())
}

#[cfg(target_arch = "wasm32")]
pub(super) fn render_remote_upload_warning(warning: &crate::api::DashboardWarning) -> Html {
    html! {
        <section class="dos-card dos-wide-card" data-state="warning">
            <span class="dos-card-label">{ warning.code.clone() }</span>
            <h2>{ "Remote-upload attention" }</h2>
            <p>{ warning.message.clone() }</p>
        </section>
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn render_remote_upload_store_card(
    store: &crate::api::RemoteUploadObjectStoreResponse,
) -> Html {
    html! {
        <section class="dos-card dos-store-card" data-state={store.upload_state.clone()} data-object-type={store.object_type.clone()}>
            <div class="dos-card-row">
                <span class="dos-card-label">{ store.store_class.clone() }</span>
                <span class="dos-status-pill">{ store.upload_state.clone() }</span>
            </div>
            <h2>{ store.display_name.clone() }</h2>
            <p>{ store.upload_message.clone() }</p>
            <dl class="dos-definition-list">
                <div>
                    <dt>{ "Bucket" }</dt>
                    <dd>{ store.bucket.clone() }</dd>
                </div>
                <div>
                    <dt>{ "Object type" }</dt>
                    <dd>{ store.object_type.clone() }</dd>
                </div>
                <div>
                    <dt>{ "Capacity used" }</dt>
                    <dd>{ format!("{} TiB · {} bps", store.capacity.used_tib, store.capacity.used_percent_basis_points) }</dd>
                </div>
                <div>
                    <dt>{ "Writer group" }</dt>
                    <dd>{ store.writer_group.clone().unwrap_or_else(|| "not configured".to_string()) }</dd>
                </div>
                <div>
                    <dt>{ "Export" }</dt>
                    <dd>{ format!("{} · {}", store.endpoint_export_mode, if store.public { "public" } else { "restricted" }) }</dd>
                </div>
            </dl>
            { if store.warnings.is_empty() {
                Html::default()
            } else {
                html! {
                    <div class="dos-card-warnings">
                        { for store.warnings.iter().map(|warning| html! {
                            <p>{ warning.message.clone() }</p>
                        }) }
                    </div>
                }
            } }
        </section>
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn render_remote_upload_state_message(label: &str, title: &str, message: &str) -> Html {
    html! {
        <section class="dos-card dos-wide-card">
            <span class="dos-card-label">{ label.to_string() }</span>
            <h2>{ title.to_string() }</h2>
            <p>{ message.to_string() }</p>
        </section>
    }
}

#[cfg(test)]
mod target_selection_tests {
    use super::*;

    fn fixture(id: &str, upload_allowed: bool) -> RemoteUploadObjectStoreResponse {
        serde_json::from_value(serde_json::json!({
            "store_id": id, "display_name": "Same display name",
            "bucket": "synthetic", "store_class": "fixture", "object_type": "fixture",
            "capacity": {"used_tib":"0","free_tib":"1","total_tib":"1","used_percent_basis_points":0},
            "writer_group": null, "writer_policy_state":"fixture", "public":false,
            "endpoint_export_mode":"fixture", "upload_allowed":upload_allowed,
            "upload_state":"fixture", "upload_message":"fixture", "warnings":[]
        }))
        .expect("valid synthetic store fixture")
    }

    #[test]
    fn selects_exact_writable_id_not_first_writable_or_duplicate_display_name() {
        let stores = [fixture("first", true), fixture("second", true)];
        assert_eq!(
            selected_writable_store(&stores, "second").map(|store| store.store_id.as_str()),
            Some("second")
        );
    }

    #[test]
    fn route_change_rejects_old_preview_and_late_response_even_after_return() {
        let mut active = PreviewRoute::new("/api/remote?a".into(), "a".into());
        let first = active.clone();
        let files = PreviewValue {
            route: first.clone(),
            value: vec!["previous-local-file"],
        };
        let reply = PreviewValue {
            route: first,
            value: "old-workspace",
        };

        let b = active.observe("/api/remote?b", "b");
        assert!(files.current(&b).is_none());
        assert!(reply.current(&b).is_none());
        assert!(!active.is_current(&files.route));

        let later_a = active.observe("/api/remote?a", "a");
        assert!(files.current(&later_a).is_none());
        assert!(reply.current(&later_a).is_none());
        assert!(!active.is_current(&reply.route));
    }

    #[test]
    fn same_explicit_route_keeps_only_current_generation_preview() {
        let mut active = PreviewRoute::new("/api/remote?a".into(), "a".into());
        let observed = active.clone();
        let current = PreviewValue {
            route: observed.clone(),
            value: "current",
        };
        assert_eq!(active.observe("/api/remote?a", "a"), observed);
        assert_eq!(current.current(&active), Some(&"current"));
        let changed_endpoint = active.observe("/new-api/remote?a", "a");
        assert!(current.current(&changed_endpoint).is_none());
    }

    #[test]
    fn unmounted_lifetime_rejects_former_current_callbacks_and_replies() {
        let mut active = PreviewRoute::new("/api/remote?a".into(), "a".into());
        let observed = active.clone();
        let preview = PreviewValue {
            route: observed.clone(),
            value: "formerly-current",
        };
        assert!(active.is_current(&observed));
        assert_eq!(preview.current(&active), Some(&"formerly-current"));

        active.deactivate();
        assert_eq!(active.generation, observed.generation);
        assert_eq!(active.store_id, observed.store_id);
        assert!(!active.is_current(&observed));
        assert!(preview.current(&active).is_none());

        // Observing again cannot revive the former component's shared state.
        let inactive = active.observe("/api/remote?a", "a");
        assert!(!active.is_current(&inactive));
        assert!(!active.is_current(&observed));
    }

    #[test]
    fn absent_or_denied_target_never_falls_back_to_a_different_writer() {
        let stores = [fixture("other", true), fixture("denied", false)];
        for id in ["missing", "denied", ""] {
            assert!(selected_writable_store(&stores, id).is_none());
        }
    }
}
