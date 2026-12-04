//! The main screen: collection tree, environment, tabs, URL bar, request
//! panel and response.

use crate::messages::Say as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use apifast_app::TreeItem;
use apifast_domain::{HttpRequest, Secret, sync_params_from_url, sync_url_from_params};
use eframe::egui::{self, RichText};

use crate::actions::{ALL, Action, Keymap};

use crate::atoms::{ColorSwatch, HintsCache, VariableHint, VariableHints};
use crate::core::{
    Command, HistoryCommand, Received, ResponseState, Snapshot, Tab, TabContext, TabKey,
    VaultCommand,
};
use crate::layout;
use crate::molecules::EnvironmentSelector;
use crate::organisms::{
    CollectionDialogs, CollectionRequest, CommandPalette, CookiesWindow, EnvironmentEditor,
    EnvironmentEvent, HistoryEvent, HistoryOf, HistoryView, PaletteItem, PaletteMode,
    RequestChange, RequestPanel, ResponseView, RunnerEvent, RunnerWindow, SettingsWindow,
    ShortcutEditor, TabBar, TabEvent, TreeEvent, TreeView, UrlBar, UrlBarEvent, VaultWindow,
    folder_name, paste_key,
};
use crate::settings::Settings;
use crate::strings::{Strings, fill};
use crate::theme::{self, ThemeChoice};

/// Closed tabs remembered, to open again.
const CLOSED_TABS: usize = 20;

/// The state the main screen keeps between frames.
#[derive(Debug, Default)]
pub struct MainScreen {
    /// Where the collections' tree and the history are, in the sidebar.
    pub sidebar_layout: layout::SidebarLayout,
    tree: TreeView,
    history: HistoryView,
    /// The environment editor window.
    pub environments: EnvironmentEditor,
    /// The editor of the workspace's global environments.
    pub global_environments: EnvironmentEditor,
    tabs: TabBar,
    request: RequestPanel,
    response: ResponseView,
    /// Where the request and the response are.
    pub layout: layout::EditorLayout,
    /// The layouts saved with a name, as kept in their file.
    saved_layouts: Vec<(String, serde_json::Value)>,
    /// The layout on screen as last kept, to tell when it changes.
    kept_layout: Option<serde_json::Value>,
    /// The Layouts window.
    pub layouts_window: crate::organisms::LayoutsWindow,
    editor: Option<Editor>,
    hints: HintsCache,
    /// The shortcuts of every action.
    pub keymap: Keymap,
    /// Whether the keymap changed since [`Self::take_keymap_change`].
    unsaved: Unsaved,
    /// Something to tell, such as entries of `keymap.yml` that were
    /// ignored, or that a request was copied as cURL.
    pub notice: Option<String>,
    /// The last copy put in the clipboard, so each goes there once.
    last_copied: Option<u64>,
    /// The last export told, so each is told once.
    last_exported: Option<u64>,
    /// The save dialog of an export: the collection, and the file chosen.
    export_dialog: Option<(PathBuf, std::sync::mpsc::Receiver<Option<PathBuf>>)>,
    /// The command palette.
    pub palette: CommandPalette,
    /// The editor of shortcuts.
    pub shortcuts: ShortcutEditor,
    /// Whether the sidebar is hidden.
    pub sidebar_hidden: bool,
    /// Tabs closed, most recent last, to open again.
    closed: Vec<TabKey>,
    /// Put the cursor in the URL on the next frame.
    focus_url: bool,
    /// The application's settings.
    pub settings: Settings,
    /// The settings window.
    pub settings_window: SettingsWindow,
    /// The theme and scale last applied, to apply a new choice once.
    applied: Option<(ThemeChoice, f32)>,
    /// The style, accent, density and code size last applied.
    look: Option<theme::Look>,
    /// The style whose font, and the code font (empty for the included
    /// one), were last installed.
    fonts: Option<(theme::Style, String)>,
    /// Closing the window with tabs that have unsaved changes.
    closing: Closing,
    /// The About window.
    pub about: crate::organisms::AboutWindow,
    /// Whether the system draws the window's decorations, as last asked.
    decorations: Option<bool>,
    /// Whether the window is transparent where nothing is drawn, so that
    /// apifast can draw its frame: rounded corners and a shadow. Set when
    /// the window opens; it cannot change later.
    pub transparent: bool,
    /// The collection key window.
    pub vault_window: VaultWindow,
    /// The cookie editor.
    pub cookies_window: CookiesWindow,
    /// The collection's git repository.
    pub git_window: crate::organisms::GitWindow,
    /// The import of a collection.
    pub import_window: crate::organisms::ImportWindow,
    /// Importing again into an imported collection.
    pub reimport_window: crate::organisms::ReimportWindow,
    /// The collection runner.
    pub runner: RunnerWindow,
    /// A collection's settings.
    pub collection_settings: crate::organisms::CollectionSettingsWindow,
    /// The scripts of a folder or a collection.
    pub scripts_window: crate::organisms::ScriptsWindow,
    /// The variables of a folder or the collection.
    pub variables_window: crate::organisms::VariablesWindow,
    /// The editor of one `{{variable}}`, opened from a field.
    pub variable_editor: crate::organisms::VariableEditor,
    /// The collections and their proxies at the last frame, for the
    /// settings window to start from.
    last_collections: Vec<CollectionProxyEntry>,
    /// The collection key being pasted in the banner.
    key_paste: String,
    /// Creating and opening collections.
    collections: CollectionDialogs,
}

/// A collection's name and proxy, as the tree last showed them.
#[derive(Debug, Clone)]
struct CollectionProxyEntry {
    root: PathBuf,
    name: String,
    settings: crate::organisms::CollectionSettings,
    /// Its tree, for the scripts of the collection and its folders.
    tree: std::sync::Arc<apifast_app::CollectionTree>,
}

/// What the folder at `path` in `items` gives every request inside.
fn folder_defaults<'a>(
    items: &'a [apifast_app::TreeItem],
    path: &str,
) -> Option<&'a apifast_domain::RequestDefaults> {
    items.iter().find_map(|item| match item {
        apifast_app::TreeItem::Folder {
            path: p, folder, ..
        } if p == path => Some(&folder.defaults),
        apifast_app::TreeItem::Folder { children, .. } => folder_defaults(children, path),
        _ => None,
    })
}

/// The folder at `path` in `items`.
fn folder_at<'a>(
    items: &'a [apifast_app::TreeItem],
    path: &str,
) -> Option<&'a apifast_domain::Folder> {
    items.iter().find_map(|item| match item {
        apifast_app::TreeItem::Folder {
            path: p, folder, ..
        } if p == path => Some(folder),
        apifast_app::TreeItem::Folder { children, .. } => folder_at(children, path),
        _ => None,
    })
}

/// Where the variable `name` of the request in `tab` can be saved: the
/// request, its folders (outermost first), the active environment and the
/// collection, each with what it defines now; and the one to pick: where
/// the value the request sees is written, or the request.
fn variable_homes(
    name: &str,
    tab: &crate::core::Tab,
    snapshot: &Snapshot,
    strings: &Strings,
) -> (Vec<crate::organisms::HomeChoice>, usize) {
    use crate::organisms::{HomeChoice, VariableHome};
    use apifast_domain::{Origin, Variable};
    let own = |list: &[Variable]| list.iter().find(|v| v.name == name).cloned();
    let mut choices = vec![HomeChoice {
        home: VariableHome::Request,
        label: strings.origin_request.to_owned(),
        current: own(&tab.request().variables),
    }];
    let tree = (snapshot.collection.as_ref())
        .filter(|c| c.root == tab.root)
        .map(|c| c.tree.clone());
    if let Some(tree) = &tree {
        let path = tab.path.as_str();
        let ancestors = (path.match_indices('/')).map(|(at, _)| &path[..at]);
        for folder_path in ancestors {
            if let Some(folder) = folder_at(&tree.items, folder_path) {
                choices.push(HomeChoice {
                    home: VariableHome::Folder(folder_path.to_owned()),
                    label: format!("{} {}", strings.origin_folder, folder.name),
                    current: own(&folder.defaults.variables),
                });
            }
        }
    }
    if let Some(environment) = (snapshot.environment.as_ref()).and_then(|active| {
        snapshot
            .environment_files
            .iter()
            .find(|e| &e.name == active)
    }) {
        choices.push(HomeChoice {
            home: VariableHome::Environment(environment.name.clone()),
            label: format!("{} {}", strings.origin_environment, environment.name),
            current: own(&environment.variables),
        });
    }
    if let Some(tree) = &tree {
        choices.push(HomeChoice {
            home: VariableHome::Collection,
            label: strings.origin_collection.to_owned(),
            current: own(&tree.collection.defaults.variables),
        });
    }
    if let Some(global) = (snapshot.global_environment.as_ref())
        .and_then(|active| (snapshot.global_environment_files.iter()).find(|e| &e.name == active))
    {
        choices.push(HomeChoice {
            home: VariableHome::Global(global.name.clone()),
            label: format!("{} {}", strings.origin_global, global.name),
            current: own(&global.variables),
        });
    }
    // The value the request sees, or the file one a runtime value hides.
    let resolved = tab.context.variables.get(name);
    let origins = resolved.map(|v| {
        std::iter::once(&v.origin)
            .chain(v.overridden.iter().rev())
            .cloned()
            .collect::<Vec<_>>()
    });
    let chosen = (origins.unwrap_or_default().iter())
        .find_map(|origin| {
            choices
                .iter()
                .position(|choice| match (origin, &choice.home) {
                    (Origin::Request, VariableHome::Request)
                    | (Origin::Collection, VariableHome::Collection)
                    | (Origin::Global, VariableHome::Global(_))
                    | (Origin::Environment(_), VariableHome::Environment(_)) => true,
                    (Origin::Folder(index), VariableHome::Folder(_)) => {
                        let folder = tab.context.folders.get(*index);
                        folder.is_some_and(|name| choice.label.ends_with(name.as_str()))
                    }
                    _ => false,
                })
        })
        .unwrap_or(0);
    (choices, chosen)
}

/// The command that saves `edit`, for the request in `tab`.
fn variable_command(
    edit: crate::organisms::VariableEdit,
    tab: &crate::core::Tab,
    snapshot: &Snapshot,
) -> Option<Command> {
    use crate::organisms::{VariableHome, set_variable};
    let crate::organisms::VariableEdit { name, home, value } = edit;
    let tree = (snapshot.collection.as_ref())
        .filter(|c| c.root == tab.root)
        .map(|c| c.tree.clone());
    match home {
        VariableHome::Request => {
            let mut request = tab.request().clone();
            set_variable(&mut request.variables, &name, value);
            Some(Command::Edit {
                tab: tab.key(),
                request: Box::new(request),
            })
        }
        VariableHome::Folder(path) => {
            let tree = tree?;
            let mut variables = folder_at(&tree.items, &path)?.defaults.variables.clone();
            set_variable(&mut variables, &name, value);
            Some(Command::SaveVariables {
                root: tab.root.clone(),
                folder: Some(path),
                variables,
            })
        }
        VariableHome::Environment(environment) => {
            let files = snapshot.environment_files.iter();
            let mut environment = files.into_iter().find(|e| e.name == environment)?.clone();
            set_variable(&mut environment.variables, &name, value);
            Some(Command::SaveEnvironment(Box::new(environment)))
        }
        VariableHome::Global(global) => {
            let files = snapshot.global_environment_files.iter();
            let mut environment = files.into_iter().find(|e| e.name == global)?.clone();
            set_variable(&mut environment.variables, &name, value);
            Some(Command::GlobalEnvironment(
                crate::core::GlobalCommand::Save(Box::new(environment)),
            ))
        }
        VariableHome::Collection => {
            let mut variables = tree?.collection.defaults.variables.clone();
            set_variable(&mut variables, &name, value);
            Some(Command::SaveVariables {
                root: tab.root.clone(),
                folder: None,
                variables,
            })
        }
    }
}

/// The settings of each loaded collection, for the settings window.
fn collection_settings_of(snapshot: &Snapshot) -> Vec<CollectionProxyEntry> {
    (snapshot.collections.iter())
        .filter_map(|c| {
            let tree = c.tree.clone()?;
            let collection = &tree.collection;
            Some(CollectionProxyEntry {
                root: c.root.clone(),
                name: c.name.clone(),
                settings: crate::organisms::CollectionSettings {
                    proxy: collection.proxy.clone(),
                    client_certificates: collection.client_certificates.clone(),
                    dns_overrides: collection.dns_overrides.clone(),
                },
                tree: tree.clone(),
            })
        })
        .collect()
}

/// Where closing the window is, when the settings ask before closing with
/// unsaved changes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Closing {
    /// Not closing.
    #[default]
    No,
    /// Asking what to do.
    Asking,
    /// Saving every tab, to close once they are saved.
    Saving,
    /// Closing: the next request to close goes through.
    Allowed,
    /// Quit was asked for: the window is asked to close on this frame, and
    /// that request may be asked about.
    Quit,
}

/// What changed and is not saved yet.
#[derive(Debug, Default)]
struct Unsaved {
    keymap: bool,
    settings: bool,
    layouts: bool,
}

/// The interface's own copy of the active tab's contents. Edits change it
/// at once and are sent to the core; it is replaced from the snapshot only
/// when another tab is shown or the core changes the contents itself (a
/// new [`Tab::revision`]), so keys typed before the core answers are kept.
#[derive(Debug)]
struct Editor {
    key: TabKey,
    revision: u64,
    request: HttpRequest,
}

impl Editor {
    fn follows(&self, tab: &Tab) -> bool {
        tab.is(&self.key) && self.revision == tab.revision
    }
}

impl MainScreen {
    /// Draws `snapshot` and returns the commands the user asked for: in
    /// the window's frame when apifast draws it ([`Self::framed`]).
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &Snapshot,
        strings: &Strings,
    ) -> Vec<Command> {
        if self.framed(ui.ctx()) {
            crate::chrome::window_frame(ui, |ui, corner| self.screen(ui, corner, snapshot, strings))
        } else {
            self.screen(ui, 0, snapshot, strings)
        }
    }

    /// Whether apifast draws the window's frame (rounded corners, shadow):
    /// with its own title bar, in a transparent window, not maximized.
    pub fn framed(&self, ctx: &egui::Context) -> bool {
        self.transparent
            && self.settings.draws_title_bar()
            && !crate::chrome::maximized(ctx)
            && !ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
    }

    /// The screen, its outer corners rounded by `corner` points.
    fn screen(
        &mut self,
        ui: &mut egui::Ui,
        corner: u8,
        snapshot: &Snapshot,
        strings: &Strings,
    ) -> Vec<Command> {
        self.take_copied(ui.ctx(), snapshot, strings);
        self.take_exported(snapshot, strings);
        let collection = snapshot.collection.as_ref();
        self.last_collections = collection_settings_of(snapshot);
        let active = snapshot.active_tab();
        let hints = self.follow(active, strings);
        let sending = active.is_some_and(|tab| tab.response.is_sending());
        let selected = snapshot.active.as_ref();
        self.request.format_shortcuts = Some(self.keymap.shortcuts(Action::FormatBody));
        self.request.token_busy =
            snapshot.getting_token.is_some() && snapshot.getting_token == snapshot.active;
        self.request.files.root = selected.map(|key| key.root.clone());
        self.request.connection.open = active.is_some_and(is_connected);
        self.response.pretty_limit = Some(self.settings.pretty_limit());
        let focus_url = std::mem::take(&mut self.focus_url);
        let notice = self.notice.as_deref();
        let (empty, empty_actions) = self.empty_state(ui.ctx(), collection.is_some(), strings);
        let mut empty_pick = None;
        let mut sidebar_shown = !self.sidebar_hidden;
        let (sidebar, history) = (&mut self.sidebar_layout, &mut self.history);
        let (tree, tabs, panels, editor) = (
            &mut self.tree,
            &mut self.tabs,
            (&mut self.request, &mut self.response, &mut self.layout),
            &mut self.editor,
        );
        // Shortcuts pressed in a pane's own window, run with the others.
        let mut window_keys = Vec::new();
        let keys = (&self.keymap, &mut window_keys);
        let key_paste = &mut self.key_paste;

        let mut resolve = None;
        let mut pasted_key = None;
        let mut save_captures = None;
        let mut create_here = None;
        let (
            (environment, edit_environments, menu),
            open_git,
            (tree_event, picked, asked),
            (tab_event, (url_event, edited)),
        ) = layout::workbench(
            ui,
            corner,
            bars(snapshot, self.settings.draws_title_bar(), strings),
            (&mut sidebar_shown, |ui: &mut egui::Ui| {
                sidebar_area(ui, (sidebar, tree, history), snapshot, strings)
            }),
            |ui| {
                tabs.names = (snapshot.collections.iter())
                    .map(|c| (c.root.clone(), c.name.clone()))
                    .collect();
                let tab_event = tabs.show(ui, &snapshot.tabs, selected, strings);
                ui.separator();
                create_here = messages(ui, snapshot, notice, strings);
                (pasted_key, save_captures) = banners(ui, snapshot, key_paste, strings);
                let (Some(tab), Some(editor)) = (active, editor.as_mut()) else {
                    empty_pick =
                        crate::molecules::empty_state(ui, &empty).map(|i| empty_actions[i]);
                    return (tab_event, (None, false));
                };
                if tab.conflict {
                    resolve = conflict_banner(ui, strings);
                }
                panels.1.history = earlier_responses(snapshot, tab);
                let area = (panels, &*hints, sending, focus_url, keys);
                let edits = editor_area(ui, tab, &mut editor.request, area, strings);
                (tab_event, edits)
            },
        );

        let token = self.request.token_action.take();
        let mut commands = banner_commands(
            (pasted_key, token, save_captures, resolve),
            collection,
            active,
        );
        if std::mem::take(&mut self.request.fetch_schema)
            && let Some(tab) = active
        {
            commands.push(Command::FetchSchema(tab.key()));
        }
        self.sidebar_hidden = !sidebar_shown;
        let menu = menu.or(empty_pick);
        commands.extend(self.bar_commands((open_git, edit_environments, menu), snapshot, strings));
        commands.extend(self.collection_commands(ui, (create_here, asked), snapshot, strings));
        commands.extend(self.windows(ui, snapshot, &hints, strings));
        commands.extend(environment);
        if let Some((root, event)) = tree_event {
            commands.extend(self.tree_commands(root, event));
        }
        let in_response = self.response.history_event.take();
        commands.extend(picked.or(in_response).map(history_command));
        commands.extend(self.editor_commands(edited, url_event.as_ref()));
        if let Some(event) = tab_event {
            commands.extend(self.tab_commands(event));
        }
        commands.extend(self.keys(ui, snapshot, sending, strings));
        for action in window_keys {
            commands.extend(self.run(action, snapshot, strings));
        }
        commands.extend(self.confirm_close(ui.ctx(), snapshot, strings));
        commands
    }

    /// When the window is asked to close while tabs have unsaved changes
    /// and the settings say to ask: asks whether to save them all and
    /// close, close without saving (they are kept as drafts), or stay.
    fn confirm_close(
        &mut self,
        ctx: &egui::Context,
        snapshot: &Snapshot,
        strings: &Strings,
    ) -> Option<Command> {
        if self.closing == Closing::Quit {
            // Comes back on the next frame as a request to close, which
            // the code below may ask about.
            self.closing = Closing::No;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let unsaved = snapshot.tabs.iter().filter(|tab| tab.is_dirty()).count();
        if ctx.input(|i| i.viewport().close_requested())
            && self.closing != Closing::Allowed
            && self.settings.confirm_close
            && unsaved > 0
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.closing = Closing::Asking;
        }
        let close = |closing: &mut Closing| {
            *closing = Closing::Allowed;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        };
        match self.closing {
            Closing::No | Closing::Allowed | Closing::Quit => None,
            Closing::Saving if unsaved == 0 => {
                close(&mut self.closing);
                None
            }
            // A save that failed says why, and the question comes back.
            Closing::Saving => {
                if snapshot.error.is_some() {
                    self.closing = Closing::Asking;
                }
                None
            }
            Closing::Asking => {
                let modal = egui::Modal::new(egui::Id::unique("confirm-close")).show(ctx, |ui| {
                    ui.label(RichText::new(strings.close_title).strong());
                    ui.label(strings.count(&strings.close_unsaved, unsaved, &[]));
                    let muted = theme::palette(ui).text_muted;
                    ui.label(
                        RichText::new(strings.settings_confirm_close_hint)
                            .small()
                            .color(muted),
                    );
                    ui.add_space(theme::space::M);
                    ui.horizontal(|ui| {
                        if ui.button(strings.close_save_all).clicked() {
                            Some(Closing::Saving)
                        } else if ui.button(strings.close_anyway).clicked() {
                            Some(Closing::Allowed)
                        } else if ui.button(strings.cancel).clicked() {
                            Some(Closing::No)
                        } else {
                            None
                        }
                    })
                    .inner
                });
                let choice = match modal.inner {
                    None if modal.should_close() => Some(Closing::No),
                    choice => choice,
                };
                match choice? {
                    Closing::Allowed => {
                        close(&mut self.closing);
                        None
                    }
                    Closing::Saving => {
                        self.closing = Closing::Saving;
                        Some(Command::SaveAll)
                    }
                    other => {
                        self.closing = other;
                        None
                    }
                }
            }
        }
    }

    /// The commands of the editor: the edits made, a WebSocket message to
    /// send, and sending or cancelling from the URL bar.
    fn editor_commands(&mut self, edited: bool, url_event: Option<&UrlBarEvent>) -> Vec<Command> {
        let mut commands = Vec::new();
        if let (true, Some(editor)) = (edited, &self.editor) {
            commands.push(Command::Edit {
                tab: editor.key.clone(),
                request: Box::new(editor.request.clone()),
            });
        }
        // After the edit, so the message goes as it is on screen.
        if let Some(index) = self.request.connection.send.take() {
            commands.push(Command::SendMessage(index));
        }
        let connection = &mut self.request.connection;
        if std::mem::take(&mut connection.end) {
            commands.push(Command::EndStream);
        }
        if std::mem::take(&mut connection.load_methods)
            && let Some(editor) = &self.editor
        {
            commands.push(Command::LoadMethods(editor.key.clone()));
        }
        match url_event {
            Some(UrlBarEvent::Send) => commands.extend(self.send_commands()),
            Some(UrlBarEvent::Cancel) => commands.push(Command::Cancel),
            Some(UrlBarEvent::Edited | UrlBarEvent::PastedCurl(_)) | None => {}
        }
        commands
    }

    /// Sending the active request; calling a gRPC one sends the message
    /// shown first.
    fn send_commands(&self) -> Vec<Command> {
        let grpc = (self.editor.as_ref()).is_some_and(|e| e.request.body.is_grpc());
        let mut commands = vec![Command::Send];
        if grpc {
            commands.push(Command::SendMessage(self.request.connection.shown));
        }
        commands
    }

    /// The commands for collections: a folder to create one in, an action
    /// from the sidebar, and what the dialogs ask for.
    fn collection_commands(
        &mut self,
        ui: &egui::Ui,
        (create_here, asked): (Option<PathBuf>, Option<SidebarAsk>),
        snapshot: &Snapshot,
        strings: &Strings,
    ) -> Vec<Command> {
        let mut commands = Vec::new();
        if let Some(folder) = create_here {
            commands.push(collection_command(CollectionRequest::Create {
                name: folder.file_name().map_or_else(
                    || strings.new_collection_title.to_owned(),
                    |n| n.to_string_lossy().into_owned(),
                ),
                folder,
            }));
        }
        match asked {
            Some(SidebarAsk::Action(action)) => {
                commands.extend(self.run(action, snapshot, strings));
            }
            Some(SidebarAsk::Workspace(folder)) => commands.push(Command::OpenWorkspace(folder)),
            Some(SidebarAsk::NewWorkspace) => {
                let workspace = snapshot.workspace.as_ref();
                let parent = (workspace.and_then(|w| w.folder.parent()))
                    .map_or_else(|| snapshot.default_parent.clone(), Path::to_path_buf);
                self.collections.new_workspace(&parent);
            }
            Some(SidebarAsk::OpenWorkspace) => self.collections.open_workspace(),
            Some(SidebarAsk::RenameWorkspace) => {
                let name = snapshot.workspace.as_ref().map_or("", |w| w.name.as_str());
                self.collections.rename_workspace(name);
            }
            None => {}
        }
        if let Some(request) = self.collections.show(ui.ctx(), strings) {
            commands.push(collection_command(request));
        }
        commands
    }

    /// The commands of what the tree reported about the collection at
    /// `root`; some open a window about it.
    fn tree_commands(&mut self, root: PathBuf, event: TreeEvent) -> Vec<Command> {
        let focus = Command::FocusCollection(root.clone());
        match event {
            TreeEvent::Expand(expanded) => vec![Command::ExpandCollection { root, expanded }],
            TreeEvent::Environments => {
                self.environments.open = true;
                vec![focus]
            }
            TreeEvent::CollectionKey => {
                self.vault_window.open = true;
                vec![focus]
            }
            TreeEvent::Cookies => {
                self.cookies_window.open = true;
                vec![focus]
            }
            TreeEvent::Reimport => {
                self.reimport_window.open();
                vec![focus, Command::OpenReimport(root)]
            }
            TreeEvent::ExportPostman => {
                let name = (self.last_collections.iter())
                    .find(|c| c.root == root)
                    .map_or_else(|| "collection".to_owned(), |c| folder_name(&c.name));
                self.export_dialog = Some((root, save_dialog(&name)));
                vec![focus]
            }
            TreeEvent::CopyAs(path, language) => {
                vec![Command::CopyAs(TabKey::new(root, path), language)]
            }
            TreeEvent::Close => vec![Command::CloseCollection(root)],
            TreeEvent::Remove => vec![Command::RemoveCollection(root)],
            TreeEvent::Settings => {
                if let Some(entry) = self.last_collections.iter().find(|c| c.root == root) {
                    self.collection_settings.open_for(
                        root.clone(),
                        entry.name.clone(),
                        entry.settings.clone(),
                    );
                }
                vec![focus]
            }
            TreeEvent::Scripts { folder, label } => {
                if let Some(entry) = self.last_collections.iter().find(|c| c.root == root) {
                    let scripts = match &folder {
                        None => Some(entry.tree.collection.defaults.scripts.clone()),
                        Some(path) => folder_defaults(&entry.tree.items, path)
                            .map(|defaults| defaults.scripts.clone()),
                    };
                    if let Some(scripts) = scripts {
                        let target = crate::organisms::ScriptsTarget {
                            root: root.clone(),
                            folder,
                        };
                        self.scripts_window.open_for(target, label, scripts);
                    }
                }
                vec![focus]
            }
            TreeEvent::Variables { folder, label } => {
                if let Some(entry) = self.last_collections.iter().find(|c| c.root == root) {
                    let defaults = match &folder {
                        None => Some(&entry.tree.collection.defaults),
                        Some(path) => folder_defaults(&entry.tree.items, path),
                    };
                    if let Some(defaults) = defaults {
                        let variables = defaults.variables.clone();
                        let target = crate::organisms::VariablesTarget {
                            root: root.clone(),
                            folder,
                        };
                        self.variables_window.open_for(target, label, variables);
                    }
                }
                vec![focus]
            }
            TreeEvent::Run { folder, label } => {
                self.runner.open_for(root.clone(), folder, label);
                vec![focus]
            }
            TreeEvent::RequestSelected(path) => vec![Command::OpenRequest(TabKey::new(root, path))],
            TreeEvent::CreateRequest { folder, name } => {
                vec![Command::CreateRequest { root, folder, name }]
            }
            TreeEvent::CreateFolder { parent, name } => {
                vec![Command::CreateFolder { root, parent, name }]
            }
            TreeEvent::Rename { item, name } => vec![Command::Rename { root, item, name }],
            TreeEvent::Delete(item) => vec![Command::Delete { root, item }],
            TreeEvent::Move { item, placement } => vec![Command::Move {
                root,
                item,
                placement,
            }],
        }
    }

    /// The commands of the shortcuts pressed this frame. Keys go to the
    /// palette or the shortcut editor while they are up.
    fn keys(
        &mut self,
        ui: &egui::Ui,
        snapshot: &Snapshot,
        sending: bool,
        strings: &Strings,
    ) -> Vec<Command> {
        if self.palette.open.is_some() || self.shortcuts.capturing() {
            return Vec::new();
        }
        let available = available_actions(sending);
        let pressed = ui.input_mut(|i| self.keymap.pressed(i, &available));
        pressed
            .into_iter()
            .flat_map(|action| self.run(action, snapshot, strings))
            .collect()
    }

    /// Whether the settings changed since the last call, so they can be
    /// saved and the core told.
    pub fn take_settings_change(&mut self) -> bool {
        std::mem::take(&mut self.unsaved.settings)
    }

    /// The sidebar's panes that are in windows of their own: the tree and
    /// the history work there as in the sidebar, which may be hidden.
    /// Returns what they asked for.
    fn sidebar_windows(
        &mut self,
        ctx: &egui::Context,
        snapshot: &Snapshot,
        strings: &Strings,
    ) -> Vec<Command> {
        let out = self.sidebar_layout.out().to_vec();
        if out.is_empty() {
            return Vec::new();
        }
        let sending = (snapshot.active_tab()).is_some_and(|tab| tab.response.is_sending());
        let keys = (&self.keymap, available_actions(sending));
        let (tree, history) = (&mut self.tree, &mut self.history);
        let (mut tree_event, mut history_event) = (None, None);
        let mut draw = |ui: &mut egui::Ui, pane| {
            let (tree_now, history_now) = side_pane(ui, pane, (tree, history), snapshot, strings);
            tree_event = tree_now.or(tree_event.take());
            history_event = history_now.or(history_event.take());
        };
        let mut windows = Vec::new();
        for (pane, size) in out {
            let title = side_title(pane, strings);
            let window = pane_window(ctx, (pane, &title, size), &keys, strings, &mut draw);
            windows.push((pane, window));
        }
        let mut pressed = Vec::new();
        for (pane, window) in windows {
            if window.back {
                self.sidebar_layout.bring_back(pane);
            } else if let Some(size) = window.size {
                self.sidebar_layout.resized(pane, size);
            }
            pressed.extend(window.pressed);
        }
        let mut commands = Vec::new();
        if let Some((root, event)) = tree_event {
            commands.extend(self.tree_commands(root, event));
        }
        commands.extend(history_event.map(history_command));
        for action in pressed {
            commands.extend(self.run(action, snapshot, strings));
        }
        commands
    }

    /// Takes the layouts kept in a file: the one on screen as data, and
    /// those saved with a name. Tells whether the one on screen could not
    /// be read; the default stands in for it.
    pub fn set_layouts(
        &mut self,
        (current, saved): (Option<serde_json::Value>, Vec<(String, serde_json::Value)>),
    ) -> bool {
        self.saved_layouts = saved;
        let Some(current) = current else {
            return false;
        };
        if self.apply_layouts(current) {
            self.kept_layout = Some(self.layouts_json());
            false
        } else {
            true
        }
    }

    /// Both layouts as data: the editor's and the sidebar's.
    fn layouts_json(&self) -> serde_json::Value {
        serde_json::json!({
            "editor": self.layout.to_json(),
            "sidebar": self.sidebar_layout.to_json(),
        })
    }

    /// Puts layouts kept with [`Self::layouts_json`] on screen. One with
    /// the editor's alone, as the first versions kept it, leaves the
    /// sidebar as it is by default. Returns whether they could be read.
    fn apply_layouts(&mut self, value: serde_json::Value) -> bool {
        let (editor, sidebar) = match value.get("editor") {
            Some(editor) => (editor.clone(), value.get("sidebar").cloned()),
            None => (value, None),
        };
        let Some(editor) = layout::EditorLayout::from_json(editor) else {
            return false;
        };
        let sidebar = match sidebar.map(layout::SidebarLayout::from_json) {
            Some(Some(sidebar)) => sidebar,
            Some(None) => return false,
            None => layout::SidebarLayout::default(),
        };
        self.layout = editor;
        self.sidebar_layout = sidebar;
        true
    }

    /// What to write to the layouts' file, if it changed since it was last
    /// taken: the layout on screen, as data, and those saved with a name.
    pub fn take_layouts_change(
        &mut self,
    ) -> Option<(serde_json::Value, Vec<(String, serde_json::Value)>)> {
        let current = self.layouts_json();
        let saved = std::mem::take(&mut self.unsaved.layouts);
        if !saved && self.kept_layout.as_ref() == Some(&current) {
            return None;
        }
        self.kept_layout = Some(current.clone());
        Some((current, self.saved_layouts.clone()))
    }

    /// Does what was asked in the Layouts window.
    fn layout_event(&mut self, event: crate::organisms::LayoutEvent, strings: &Strings) {
        use crate::organisms::LayoutEvent;
        if let LayoutEvent::Apply(index) = event {
            let found = self.saved_layouts.get(index).cloned();
            if !found.is_some_and(|(_, value)| self.apply_layouts(value)) {
                self.notice = Some(strings.layout_not_understood.to_owned());
            }
            return;
        }
        let value = self.layouts_json();
        let saved = &mut self.saved_layouts;
        match event {
            LayoutEvent::Apply(_) => {}
            LayoutEvent::SaveAs(name) => match saved.iter_mut().find(|(other, _)| *other == name) {
                Some(same) => same.1 = value,
                None => saved.push((name, value)),
            },
            LayoutEvent::Rename(index, name) => {
                // A layout that had the new name is replaced by this one.
                let other = saved.iter().position(|(other, _)| *other == name);
                if let Some(entry) = saved.get_mut(index) {
                    entry.0 = name;
                }
                if let Some(other) = other.filter(|other| *other != index) {
                    saved.remove(other);
                }
            }
            LayoutEvent::Delete(index) => {
                if index < saved.len() {
                    saved.remove(index);
                }
            }
            LayoutEvent::Reset => {
                self.layout = layout::EditorLayout::default();
                self.sidebar_layout = layout::SidebarLayout::default();
                return;
            }
        }
        self.unsaved.layouts = true;
    }

    /// Applies the appearance and the editor of the settings, on every
    /// screen. The scale waits until the mouse is released, so a slider
    /// being dragged does not move under the pointer; a scale changed with
    /// `Ctrl+=` or `Ctrl+-` goes back into the settings. A code font that
    /// cannot be used is told.
    pub fn apply_appearance(&mut self, ctx: &egui::Context, strings: &Strings) {
        let drawn = self.settings.draws_title_bar();
        if self.decorations != Some(!drawn) {
            if crate::chrome::SUPPORTED {
                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!drawn));
            }
            self.decorations = Some(!drawn);
        }
        if drawn {
            crate::chrome::resize_edges(ctx, self.framed(ctx));
        }
        let look = self.settings.look();
        if self.look != Some(look) {
            theme::apply_style(ctx, look);
            self.look = Some(look);
        }
        self.settings.editor().set(ctx);
        let (style, code_font) = (self.settings.style, &self.settings.code_font);
        if self.fonts.as_ref().map(|(s, f)| (*s, f)) != Some((style, code_font)) {
            self.fonts = Some((style, code_font.clone()));
            if let Err(problem) = theme::fonts(ctx, style, code_font) {
                let error = match problem {
                    theme::FontProblem::Unreadable(error) => error,
                    theme::FontProblem::NotAFont => strings.settings_code_font_invalid.to_owned(),
                };
                self.notice = Some(fill(strings.settings_code_font_error, &[("error", &error)]));
            }
        }
        let settings = &mut self.settings;
        if let Some((_, scale)) = self.applied
            && (ctx.zoom_factor() - scale).abs() > f32::EPSILON
        {
            settings.ui_scale = ctx.zoom_factor();
            self.applied = Some((settings.theme, settings.ui_scale));
            self.unsaved.settings = true;
        }
        if self.applied == Some((settings.theme, settings.ui_scale)) {
            return;
        }
        theme::apply(ctx, settings.theme);
        if !ctx.input(|i| i.pointer.any_down()) {
            ctx.set_zoom_factor(settings.ui_scale);
            self.applied = Some((settings.theme, settings.ui_scale));
        }
    }

    /// Whether the keymap changed since the last call, so it can be saved.
    pub fn take_keymap_change(&mut self) -> bool {
        std::mem::take(&mut self.unsaved.keymap)
    }

    /// The window of the workspace's global environments, opened from the
    /// environments window.
    fn global_environments_window(
        &mut self,
        ctx: &egui::Context,
        snapshot: &Snapshot,
        hints: &VariableHints,
        strings: &Strings,
    ) -> Vec<Command> {
        if std::mem::take(&mut self.environments.open_global) {
            self.global_environments.global = true;
            self.global_environments.open = true;
        }
        let files = (
            snapshot.global_environment_files.as_slice(),
            &snapshot.global_vault,
        );
        let events = (self.global_environments).show(ctx, files, None, hints, strings);
        events.into_iter().map(global_command).collect()
    }

    /// The editor of one `{{variable}}`: a field asks for it (Ctrl+click),
    /// or the shortcut does for the variable under the text cursor. It
    /// edits for the active request, and saves where the user chooses.
    fn variable_window(
        &mut self,
        ctx: &egui::Context,
        snapshot: &Snapshot,
        hints: &VariableHints,
        strings: &Strings,
    ) -> Vec<Command> {
        use crate::atoms::variable_edit;
        if std::mem::take(&mut self.variable_editor.at_cursor)
            && let Some(name) = variable_edit::at_cursor(ctx)
        {
            variable_edit::ask(ctx, &name);
        }
        let tab = snapshot.active_tab();
        if let Some(name) = variable_edit::take(ctx)
            && let Some(tab) = tab
        {
            let (choices, chosen) = variable_homes(&name, tab, snapshot, strings);
            let resolved = tab.context.variables.get(&name);
            let fallback = (resolved.filter(|v| !v.secret))
                .and_then(|v| v.value.as_ref())
                .map(|v| v.data.clone())
                .unwrap_or_default();
            let now = hints.get(&name).cloned();
            (self.variable_editor).open((name, now), choices, chosen, fallback);
        }
        let (Some(edit), Some(tab)) = (self.variable_editor.show(ctx, strings), tab) else {
            return Vec::new();
        };
        // The request's own go to the copy being edited, which the screen
        // keeps until the tab's revision changes.
        if edit.home == crate::organisms::VariableHome::Request
            && let Some(editor) = self.editor.as_mut().filter(|e| e.key == tab.key())
        {
            crate::organisms::set_variable(&mut editor.request.variables, &edit.name, edit.value);
            return vec![Command::Edit {
                tab: editor.key.clone(),
                request: Box::new(editor.request.clone()),
            }];
        }
        variable_command(edit, tab, snapshot).into_iter().collect()
    }

    /// The windows of a collection or a folder: its scripts, its variables
    /// and the collection's settings. What to save, once the user saves.
    fn collection_windows(
        &mut self,
        ctx: &egui::Context,
        hints: &VariableHints,
        strings: &Strings,
    ) -> Vec<Command> {
        let mut commands = Vec::new();
        if let Some((target, scripts)) = self.scripts_window.show(ctx, strings) {
            commands.push(Command::SaveScripts {
                root: target.root,
                folder: target.folder,
                scripts,
            });
        }
        if let Some((target, variables)) = self.variables_window.show(ctx, hints, strings) {
            commands.push(Command::SaveVariables {
                root: target.root,
                folder: target.folder,
                variables,
            });
        }
        if let Some((root, settings)) = self.collection_settings.show(ctx, strings) {
            commands.push(Command::SaveCollectionSettings {
                root,
                proxy: settings.proxy,
                client_certificates: settings.client_certificates,
                dns_overrides: settings.dns_overrides,
            });
        }
        commands
    }

    /// The windows over the screen: environments, shortcuts and the
    /// palette. Returns the commands they ask for.
    fn windows(
        &mut self,
        ui: &egui::Ui,
        snapshot: &Snapshot,
        hints: &VariableHints,
        strings: &Strings,
    ) -> Vec<Command> {
        let mut commands = Vec::new();
        let ctx = ui.ctx().clone();
        let context = snapshot.active_tab().map(|tab| tab.context.as_ref());
        let files = (snapshot.environment_files.as_slice(), &snapshot.vault);
        let events = self.environments.show(&ctx, files, context, hints, strings);
        commands.extend(events.into_iter().map(environment_command));
        commands.extend(self.global_environments_window(&ctx, snapshot, hints, strings));
        let vault = self.vault_window.show(&ctx, &snapshot.vault, strings);
        commands.extend(vault.into_iter().map(Command::Vault));
        let collection = (snapshot.collection.as_ref()).map(|c| c.tree.collection.name.as_str());
        let cookies =
            (self.cookies_window).show(&ctx, collection, &snapshot.cookies, now_ms(), strings);
        commands.extend(cookies.into_iter().map(Command::Cookies));
        let git = self.git_window.show(&ctx, snapshot.git.as_ref(), strings);
        commands.extend(git.into_iter().map(Command::Git));
        let import = self
            .import_window
            .show(&ctx, snapshot.import.as_ref(), strings);
        commands.extend(import.map(|event| match event {
            crate::organisms::ImportEvent::Review {
                collection,
                environments,
            } => Command::PlanImport {
                collection,
                environments,
            },
            crate::organisms::ImportEvent::Import(target) => Command::ApplyImport(target),
            crate::organisms::ImportEvent::Close => Command::CloseImport,
        }));
        commands.extend(self.take_export_file());
        let reimport = (self.reimport_window).show(&ctx, snapshot.reimport.as_ref(), strings);
        commands.extend(reimport.map(|event| match event {
            crate::organisms::ReimportEvent::Review(file) => Command::PlanReimport(file),
            crate::organisms::ReimportEvent::Apply(keys) => Command::ApplyReimport(keys),
            crate::organisms::ReimportEvent::Close => Command::CloseReimport,
        }));
        commands.extend(self.collection_windows(&ctx, hints, strings));
        commands.extend(self.variable_window(&ctx, snapshot, hints, strings));
        commands.extend(
            self.runner
                .show(&ctx, snapshot.run.as_ref(), strings)
                .map(|event| match event {
                    RunnerEvent::Run { root, settings } => Command::Run { root, settings },
                    RunnerEvent::Stop => Command::StopRun,
                    RunnerEvent::Close => Command::CloseRun,
                    RunnerEvent::OpenStep(index) => Command::OpenRunStep(index),
                }),
        );
        if self.shortcuts.show(&ctx, &mut self.keymap, strings) {
            self.unsaved.keymap = true;
        }
        self.settings_window.password_saved = snapshot.proxy_password_saved;
        if self.settings_window.show(&ctx, &mut self.settings, strings) {
            self.unsaved.settings = true;
        }
        if std::mem::take(&mut self.settings_window.open_shortcuts) {
            self.shortcuts.open = true;
        }
        (self.about).show(&ctx, &self.settings_window.folders, strings);
        commands.extend(self.sidebar_windows(&ctx, snapshot, strings));
        let names: Vec<String> = (self.saved_layouts.iter())
            .map(|(name, _)| name.clone())
            .collect();
        if let Some(event) = self.layouts_window.show(&ctx, &names, strings) {
            self.layout_event(event, strings);
        }
        if let Some(password) = self.settings_window.password_change.take() {
            commands.push(Command::SetProxyPassword(password));
        }
        if self.palette.open.is_some() {
            let items = palette_items(&ctx, snapshot, &self.keymap, strings);
            match self.palette.show(&ctx, &items, strings) {
                Some(PaletteItem::Action(action, ..)) => {
                    commands.extend(self.run(action, snapshot, strings));
                }
                Some(PaletteItem::Request(key, ..)) => commands.push(Command::OpenRequest(key)),
                Some(PaletteItem::Environment(name, _)) => {
                    commands.push(Command::SelectEnvironment(name));
                }
                None => {}
            }
        }
        commands
    }

    /// What the main area says while nothing is open in it, and the action
    /// of each of its buttons: with no collection, how to get one; with no
    /// request, how to open or make one.
    fn empty_state(
        &self,
        ctx: &egui::Context,
        has_collection: bool,
        strings: &Strings,
    ) -> (crate::molecules::EmptyState, Vec<Action>) {
        let (title, hint, actions) = if has_collection {
            let actions = vec![Action::NewRequest, Action::QuickOpen, Action::Palette];
            (strings.empty_request_title, strings.no_request, actions)
        } else {
            let actions = vec![
                Action::NewCollection,
                Action::OpenCollection,
                Action::ImportCollection,
            ];
            (
                strings.empty_collection_title,
                strings.no_collection,
                actions,
            )
        };
        let buttons = (actions.iter())
            .map(|&action| {
                let shortcut = (self.keymap.shortcuts(action).first())
                    .map(|shortcut| ctx.format_shortcut(shortcut));
                (action.label(strings), shortcut)
            })
            .collect();
        let state = crate::molecules::EmptyState {
            title: title.to_owned(),
            hint: hint.to_owned(),
            actions: buttons,
        };
        (state, actions)
    }

    /// What the bars asked for: the git window, the environment editor, or
    /// an action of the application's menu.
    fn bar_commands(
        &mut self,
        (open_git, edit_environments, menu): (bool, bool, Option<Action>),
        snapshot: &Snapshot,
        strings: &Strings,
    ) -> Vec<Command> {
        let mut commands = Vec::new();
        if open_git {
            commands.push(Command::Git(self.git_window.open()));
        }
        if edit_environments {
            self.environments.open = !self.environments.open;
        }
        if let Some(action) = menu {
            commands.extend(self.run(action, snapshot, strings));
        }
        commands
    }

    /// Does `action` if it only changes what the screen shows (the
    /// sidebar, the URL's focus, the environment editor) or quits. Returns
    /// whether it did.
    fn toggle(&mut self, action: Action) -> bool {
        match action {
            Action::FocusUrl => self.focus_url = true,
            Action::Environments => self.environments.open = !self.environments.open,
            Action::ToggleSidebar => self.sidebar_hidden = !self.sidebar_hidden,
            Action::ToggleLayout => self.layout.toggle(),
            Action::ShowHistory => {
                self.sidebar_hidden = false;
                self.sidebar_layout.bring_forward(layout::SidePane::History);
            }
            Action::FormatBody => {
                self.request.tab = crate::organisms::RequestTab::Body;
                self.request.format_now = true;
            }
            Action::EditVariable => self.variable_editor.at_cursor = true,
            Action::Quit => {
                if self.closing == Closing::No {
                    self.closing = Closing::Quit;
                }
            }
            _ => return false,
        }
        true
    }

    /// Opens the window `action` is about, if it opens one.
    fn open_window(&mut self, action: Action) -> bool {
        let open = match action {
            Action::Shortcuts => &mut self.shortcuts.open,
            Action::CollectionKey => &mut self.vault_window.open,
            Action::Cookies => &mut self.cookies_window.open,
            Action::Settings => &mut self.settings_window.open,
            Action::About => &mut self.about.open,
            Action::Layouts => &mut self.layouts_window.open,
            _ => return false,
        };
        *open = true;
        true
    }

    /// What `action` does now.
    fn run(&mut self, action: Action, snapshot: &Snapshot, strings: &Strings) -> Vec<Command> {
        let active = snapshot.active_tab();
        let sending = active.is_some_and(|tab| tab.response.is_sending());
        let position = (snapshot.active.as_ref())
            .and_then(|key| snapshot.tabs.iter().position(|tab| tab.is(key)));
        let tab_at =
            |index: usize| (snapshot.tabs.get(index)).map(|tab| Command::ActivateTab(tab.key()));
        let count = snapshot.tabs.len();
        let one = |command: Option<Command>| command.into_iter().collect();
        if self.open_window(action) || self.toggle(action) {
            return Vec::new();
        }
        match action {
            Action::Git => vec![Command::Git(self.git_window.open())],
            Action::Send if active.is_some() && !sending => self.send_commands(),
            Action::Cancel => one(sending.then_some(Command::Cancel)),
            Action::Save => one(active.map(|tab| Command::Save(tab.key()))),
            Action::SaveAll => vec![Command::SaveAll],
            Action::Palette => {
                self.palette.open(PaletteMode::All);
                Vec::new()
            }
            Action::QuickOpen => {
                self.palette.open(PaletteMode::Requests);
                Vec::new()
            }
            Action::NewRequest => {
                one(snapshot
                    .collection
                    .as_ref()
                    .map(|collection| Command::CreateRequest {
                        root: collection.root.clone(),
                        folder: String::new(),
                        name: strings.new_request_name.to_owned(),
                    }))
            }
            Action::CloseTab => match active.and_then(|tab| self.tabs.request_close(tab)) {
                Some(event) => self.tab_commands(event),
                None => Vec::new(),
            },
            Action::ReopenTab => one(self.reopen(snapshot)),
            Action::NextTab => one(position.and_then(|i| tab_at((i + 1) % count))),
            Action::PreviousTab => one(position.and_then(|i| tab_at((i + count - 1) % count))),
            Action::GoToTab(n) => one(tab_at(usize::from(n).saturating_sub(1))),
            Action::CopyAsCurl
            | Action::CopyAsJavaScript
            | Action::CopyAsPython
            | Action::CopyAsGo => copy_as(action, snapshot),
            // Done by `open_window` and `toggle`.
            Action::Send
            | Action::Shortcuts
            | Action::CollectionKey
            | Action::Cookies
            | Action::Settings
            | Action::About
            | Action::Layouts
            | Action::FocusUrl
            | Action::Environments
            | Action::ToggleSidebar
            | Action::ToggleLayout
            | Action::ShowHistory
            | Action::FormatBody
            | Action::EditVariable
            | Action::Quit => Vec::new(),
            Action::OpenCollection => {
                self.collections.open_collection();
                Vec::new()
            }
            Action::ImportCollection => {
                self.import_window.open_in(&snapshot.default_parent);
                Vec::new()
            }
            Action::NewCollection => {
                // In the active workspace's folder unless another is chosen.
                self.collections.new_collection(&snapshot.default_parent);
                Vec::new()
            }
            Action::ThemeSystem | Action::ThemeLight | Action::ThemeDark => {
                self.settings.theme = match action {
                    Action::ThemeLight => ThemeChoice::Light,
                    Action::ThemeDark => ThemeChoice::Dark,
                    _ => ThemeChoice::System,
                };
                self.unsaved.settings = true;
                Vec::new()
            }
        }
    }

    /// The last closed tab that is not open again.
    fn reopen(&mut self, snapshot: &Snapshot) -> Option<Command> {
        while let Some(key) = self.closed.pop() {
            if !snapshot.tabs.iter().any(|t| t.is(&key)) {
                return Some(Command::OpenRequest(key));
            }
        }
        None
    }

    /// The commands of a tab event; a closed tab is remembered to open
    /// again.
    fn tab_commands(&mut self, event: TabEvent) -> Vec<Command> {
        let mut closed = |key: &TabKey| {
            self.closed.retain(|k| k != key);
            self.closed.push(key.clone());
            if self.closed.len() > CLOSED_TABS {
                self.closed.remove(0);
            }
        };
        match event {
            TabEvent::Activate(path) => vec![Command::ActivateTab(path)],
            TabEvent::Close(path) => {
                closed(&path);
                vec![Command::CloseTab(path)]
            }
            TabEvent::SaveAndClose(path) => {
                closed(&path);
                vec![Command::Save(path.clone()), Command::CloseTab(path)]
            }
        }
    }

    /// Keeps the editor on the active tab, and returns the hints for its
    /// variables.
    fn follow(&mut self, active: Option<&Tab>, strings: &Strings) -> Arc<VariableHints> {
        match (active, &self.editor) {
            (Some(tab), Some(editor)) if editor.follows(tab) => {}
            (Some(tab), _) => {
                self.editor = Some(Editor {
                    key: tab.key(),
                    revision: tab.revision,
                    request: tab.request().clone(),
                });
            }
            (None, _) => self.editor = None,
        }
        match active {
            Some(tab) => {
                let context = &tab.context;
                self.hints.get(context.revision, || hints(context, strings))
            }
            None => Arc::default(),
        }
    }
}

/// What the core is asked for what was done in a history list.
fn history_command(event: HistoryEvent) -> Command {
    match event {
        HistoryEvent::Open(index) => Command::OpenHistory(index),
        HistoryEvent::Rename { id, name } => Command::History(HistoryCommand::Rename { id, name }),
        HistoryEvent::Remove(id) => Command::History(HistoryCommand::Remove(id)),
        HistoryEvent::Clear => Command::History(HistoryCommand::Clear),
    }
}

/// The earlier responses of `tab`'s request, for the response panel: the
/// history it lists is the focused collection's.
fn earlier_responses(snapshot: &Snapshot, tab: &Tab) -> Option<HistoryOf> {
    let focused = (snapshot.collection.as_ref()).is_some_and(|c| c.root == tab.root);
    focused.then(|| HistoryOf {
        entries: snapshot.history.clone(),
        path: tab.path.clone(),
        now_ms: now_ms(),
    })
}

/// The request panel, the response view and where they are.
type Panels<'a> = (
    &'a mut RequestPanel,
    &'a mut ResponseView,
    &'a mut layout::EditorLayout,
);

/// The keymap, and where to put the shortcuts pressed in a pane's own
/// window.
type WindowKeys<'a> = (&'a Keymap, &'a mut Vec<Action>);

/// The actions whose shortcuts are listened to, `sending` or not.
fn available_actions(sending: bool) -> Vec<Action> {
    (ALL.iter().copied())
        .filter(|action| match action {
            // Escape is free for everything else when not sending.
            Action::Cancel => sending,
            Action::Send => !sending,
            // The body editor takes its own shortcut.
            Action::FormatBody => false,
            _ => true,
        })
        .collect()
}

/// What happened in a pane's own window this frame.
#[derive(Debug, Default)]
struct PaneWindow {
    /// It was closed, or asked to go back: the pane goes back in its place.
    back: bool,
    /// Its size now, when the system says.
    size: Option<egui::Vec2>,
    /// The shortcuts pressed in it.
    pressed: Vec<Action>,
}

/// Shows `pane`, titled `title`, in a window of its own of `size` (ADR
/// 0015): a window of the system, drawn in the same frame as the main one,
/// or a window inside it where the system cannot open more. `draw` fills
/// it; a button above puts it back, and so does closing it.
fn pane_window<P: layout::PaneKind>(
    ctx: &egui::Context,
    (pane, title, size): (P, &str, egui::Vec2),
    (keymap, available): &(&Keymap, Vec<Action>),
    strings: &Strings,
    draw: &mut dyn FnMut(&mut egui::Ui, P),
) -> PaneWindow {
    let id = egui::ViewportId::from_hash_of(("apifast-pane", P::TREE, pane));
    let mut builder = egui::ViewportBuilder::default()
        .with_title(format!("{title} · apifast"))
        .with_inner_size(size)
        .with_min_inner_size([320.0, 240.0])
        .with_app_id("com.tryxtek.apifast");
    if let Some(icon) = crate::app::window_icon() {
        builder = builder.with_icon(icon);
    }
    ctx.show_viewport_immediate(id, builder, |ui, class| {
        let mut window = PaneWindow::default();
        let own = class != egui::ViewportClass::EmbeddedWindow;
        let mut contents = |ui: &mut egui::Ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    window.back = ui.button(strings.pane_bring_back).clicked();
                });
            });
            ui.separator();
            draw(ui, pane);
        };
        if own {
            // Its own input: closing it and its shortcuts.
            window.size = ui.input(|i| i.viewport().inner_rect.map(|rect| rect.size()));
            window.pressed = ui.input_mut(|i| keymap.pressed(i, available));
            egui::CentralPanel::default().show(ui, |ui| contents(ui));
            window.back |= ui.input(|i| i.viewport().close_requested());
        } else {
            contents(ui);
        }
        window
    })
}

/// The URL bar, then the request and its response in their panes, side
/// by side or as the user arranged them. Returns the URL bar's event and whether the request was edited, with the
/// URL and the parameter list kept in step.
fn editor_area(
    ui: &mut egui::Ui,
    tab: &Tab,
    request: &mut HttpRequest,
    ((panel, response, arrangement), hints, sending, focus_url, (keymap, pressed)): (
        Panels<'_>,
        &VariableHints,
        bool,
        bool,
        WindowKeys<'_>,
    ),
    strings: &Strings,
) -> (Option<UrlBarEvent>, bool) {
    let kind = request.kind();
    let event = UrlBar::new(
        &mut request.method,
        &mut request.url,
        hints,
        sending,
        strings,
    )
    .focus(focus_url)
    .streaming(matches!(tab.response, ResponseState::Streaming(_)))
    .kind(kind)
    .show(ui);
    let mut edited = event == Some(UrlBarEvent::Edited);
    if edited {
        sync_params_from_url(request);
        panel.note = None;
    }
    if let Some(UrlBarEvent::PastedCurl(command)) = &event {
        panel.note = paste_curl(request, command, strings);
        edited = true;
    }
    ui.separator();
    let mut change = None;
    let titles = (strings.pane_request, strings.pane_response);
    let mut draw = |ui: &mut egui::Ui, pane| match pane {
        layout::Pane::Request => {
            change = panel
                .show(ui, request, &tab.context, hints, strings)
                .or(change);
        }
        layout::Pane::Response => response.show(ui, &tab.response, strings),
    };
    let title = |pane| {
        match pane {
            layout::Pane::Request => titles.0,
            layout::Pane::Response => titles.1,
        }
        .to_owned()
    };
    arrangement.show(ui, (&title, strings.pane_take_out), &mut draw);
    let keys = (keymap, available_actions(sending));
    for (pane, size) in arrangement.out().to_vec() {
        let title = title(pane);
        let window = pane_window(ui.ctx(), (pane, &title, size), &keys, strings, &mut draw);
        if window.back {
            arrangement.bring_back(pane);
        } else if let Some(size) = window.size {
            arrangement.resized(pane, size);
        }
        pressed.extend(window.pressed);
    }
    match change {
        Some(RequestChange::Params) => {
            sync_url_from_params(request);
            edited = true;
        }
        Some(RequestChange::Other) => edited = true,
        None => {}
    }
    if std::mem::take(&mut response.example_requested)
        && let ResponseState::Received(received) = &tab.response
    {
        response.example_note = Some(match save_example(request, received, strings) {
            Ok(name) => {
                edited = true;
                format!("{} “{name}”", strings.example_saved)
            }
            Err(why) => why,
        });
    }
    (event, edited)
}

/// Whether `tab`'s WebSocket connection is open.
fn is_connected(tab: &Tab) -> bool {
    match &tab.response {
        ResponseState::Streaming(stream) => stream.read(|live| live.socket),
        _ => false,
    }
}

/// Copies the active request in the language of the "copy as" `action`.
fn copy_as(action: Action, snapshot: &Snapshot) -> Vec<Command> {
    let language = action
        .code_language()
        .unwrap_or(apifast_import::CodeLanguage::Curl);
    (snapshot.active.clone())
        .map(|key| Command::CopyAs(key, language))
        .into_iter()
        .collect()
}

/// Opens the system's save dialog for a Postman export of the collection
/// `name`, off the interface's thread.
fn save_dialog(name: &str) -> std::sync::mpsc::Receiver<Option<PathBuf>> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let file = format!("{name}.postman_collection.json");
    std::thread::spawn(move || {
        let picked = rfd::FileDialog::new()
            .set_file_name(file)
            .add_filter("Postman", &["json"])
            .save_file();
        let _ = sender.send(picked);
    });
    receiver
}

impl MainScreen {
    /// The export to ask for, once the save dialog gives its file.
    fn take_export_file(&mut self) -> Option<Command> {
        let (_, receiver) = self.export_dialog.as_ref()?;
        let picked = match receiver.try_recv() {
            Ok(picked) => picked,
            Err(std::sync::mpsc::TryRecvError::Empty) => return None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => None,
        };
        let (root, _) = self.export_dialog.take()?;
        picked.map(|file| Command::ExportPostman { root, file })
    }

    /// Says what a new export from the core did, once.
    fn take_exported(&mut self, snapshot: &Snapshot, strings: &Strings) {
        let Some(exported) = &snapshot.exported else {
            return;
        };
        if self.last_exported == Some(exported.id) {
            return;
        }
        self.last_exported = Some(exported.id);
        self.notice = Some(exported_text(exported, strings));
    }

    /// Puts a new copy from the core in the clipboard, once, and says so.
    fn take_copied(&mut self, ctx: &egui::Context, snapshot: &Snapshot, strings: &Strings) {
        let Some(copied) = &snapshot.copied else {
            return;
        };
        if self.last_copied == Some(copied.id) {
            return;
        }
        self.last_copied = Some(copied.id);
        self.notice = Some(if copied.text.is_empty() {
            let why = copied.note.as_deref().unwrap_or_default();
            format!("{} {why}", strings.copy_failed)
        } else {
            ctx.copy_text(copied.text.clone());
            let language = copied.language.label();
            match &copied.note {
                Some(missing) => fill(
                    strings.copied_missing,
                    &[("language", &language), ("missing", missing)],
                ),
                None => fill(strings.copied_as, &[("language", &language)]),
            }
        });
    }
}

/// Makes `request` the one the cURL `command` sends, keeping its name,
/// position, tests, settings, docs and examples. Returns what the screen
/// says about it: the options not kept, or why the command is not one.
fn paste_curl(request: &mut HttpRequest, command: &str, strings: &Strings) -> Option<String> {
    match apifast_import::parse_curl(command) {
        Ok(import) => {
            let new = import.request;
            request.method = new.method;
            request.url = new.url;
            request.params = new.params;
            request.headers = new.headers;
            request.body = new.body;
            request.auth = new.auth;
            (!import.ignored.is_empty())
                .then(|| format!("{} {}", strings.curl_ignored, import.ignored.join(", ")))
        }
        Err(e) => Some(format!("{}: {}", strings.curl_failed, e.say(strings))),
    }
}

/// Adds the response `received` to `request` as an example. Returns its
/// name, or why it cannot be one.
fn save_example(
    request: &mut HttpRequest,
    received: &Received,
    strings: &Strings,
) -> Result<String, String> {
    let body = &received.body;
    if body.len() > apifast_app::EXAMPLE_LIMIT as u64 {
        return Err(apifast_app::ExampleError::TooLarge.say(strings));
    }
    let bytes = body.read(0, usize::try_from(body.len()).unwrap_or(usize::MAX))?;
    let name = apifast_app::example_name(received.head.status, &request.examples);
    let example = apifast_app::example_from(&name, request, &received.head, &bytes)
        .map_err(|e| e.say(strings))?;
    request.examples.push(example);
    Ok(name)
}

/// What the fields show about each variable: its value (hidden if secret)
/// and its origin, in the interface's language.
fn hints(context: &TabContext, strings: &Strings) -> VariableHints {
    context
        .variables
        .iter()
        .map(|(name, variable)| {
            let value = match (&variable.value, variable.secret) {
                (Some(value), false) => value.data.clone(),
                _ => strings.secret_hidden.to_owned(),
            };
            let origin = context.origin(name, &variable.origin, strings);
            (name.to_owned(), VariableHint { value, origin })
        })
        .collect()
}

/// What the palette offers: every action but the tab numbers, then every
/// request, then every environment.
fn palette_items(
    ctx: &egui::Context,
    snapshot: &Snapshot,
    keymap: &Keymap,
    strings: &Strings,
) -> Vec<PaletteItem> {
    let mut items: Vec<PaletteItem> = (ALL.iter().copied())
        .filter(|action| !matches!(action, Action::GoToTab(_) | Action::Palette))
        .map(|action| {
            let shortcut = keymap.first(action).map(|s| ctx.format_shortcut(&s));
            PaletteItem::Action(action, action.label(strings), shortcut)
        })
        .collect();
    // Every loaded collection's requests; with several, named after it.
    let loaded: Vec<_> = (snapshot.collections.iter())
        .filter_map(|c| Some((c, c.tree.as_ref()?)))
        .collect();
    for (collection, tree) in &loaded {
        let prefix = (loaded.len() > 1).then_some(collection.name.as_str());
        requests(&tree.items, (&collection.root, prefix), &mut items);
    }
    items.push(PaletteItem::Environment(
        None,
        strings.no_environment.to_owned(),
    ));
    for name in &snapshot.environments {
        items.push(PaletteItem::Environment(Some(name.clone()), name.clone()));
    }
    items
}

/// The requests of `tree`, of the collection at `root`; their names start
/// with `prefix` when given.
fn requests(
    tree: &[TreeItem],
    (root, prefix): (&PathBuf, Option<&str>),
    out: &mut Vec<PaletteItem>,
) {
    for item in tree {
        match item {
            TreeItem::Folder { children, .. } => requests(children, (root, prefix), out),
            TreeItem::Request {
                path, name, method, ..
            } => out.push(PaletteItem::Request(
                TabKey::new(root.clone(), path.clone()),
                prefix.map_or_else(|| name.clone(), |p| format!("{p} / {name}")),
                method.clone(),
            )),
            _ => {}
        }
    }
}

/// Shown while the collection shares secrets this machine cannot open:
/// asks for the collection's key. Returns it once given.
fn key_banner(ui: &mut egui::Ui, text: &mut String, strings: &Strings) -> Option<Secret> {
    let warning = theme::palette(ui).warning;
    let mut key = None;
    egui::Frame::new()
        .fill(warning.gamma_multiply(theme::BADGE_TINT))
        .stroke(egui::Stroke::new(1.0, warning))
        .corner_radius(theme::shape(ui.ctx()).radius_medium)
        .inner_margin(theme::space::M)
        .show(ui, |ui| {
            ui.label(RichText::new(strings.vault_banner).color(warning));
            key = paste_key(ui, text, strings);
        });
    ui.add_space(theme::space::S);
    key
}

/// What the banners and the token buttons asked for: a pasted key, the
/// token of the active tab, the captures to save, a conflict resolved.
fn banner_commands(
    (pasted_key, token, save_captures, resolve): (
        Option<Secret>,
        Option<crate::organisms::TokenAction>,
        Option<bool>,
        Option<bool>,
    ),
    collection: Option<&crate::core::CollectionView>,
    active: Option<&Tab>,
) -> Vec<Command> {
    let mut commands: Vec<Command> = pasted_key
        .map(|key| Command::Vault(VaultCommand::ImportKey(key)))
        .into_iter()
        .collect();
    if let (Some(action), Some(tab)) = (token, active) {
        commands.push(match action {
            crate::organisms::TokenAction::Get => Command::GetToken(tab.key()),
            crate::organisms::TokenAction::Forget => Command::ForgetToken(tab.key()),
        });
    }
    if let (Some(save), Some(collection)) = (save_captures, collection) {
        commands.push(Command::SaveCaptures {
            root: collection.root.clone(),
            save,
        });
    }
    if let (Some(keep_draft), Some(tab)) = (resolve, active) {
        commands.push(Command::ResolveConflict {
            tab: tab.key(),
            keep_draft,
        });
    }
    commands
}

/// The banners over the editor about the focused collection: its key is
/// missing, values were captured for its environment.
fn banners(
    ui: &mut egui::Ui,
    snapshot: &Snapshot,
    key_paste: &mut String,
    strings: &Strings,
) -> (Option<Secret>, Option<bool>) {
    let key = (snapshot.vault.shares && !snapshot.vault.has_key)
        .then(|| key_banner(ui, key_paste, strings))
        .flatten();
    let captures = (snapshot.captured.as_ref()).and_then(|c| captures_banner(ui, c, strings));
    (key, captures)
}

/// Offers to write the values captured for the active environment and for
/// the collection there. Returns whether to, once the user chooses.
fn captures_banner(
    ui: &mut egui::Ui,
    captured: &crate::core::PendingCaptures,
    strings: &Strings,
) -> Option<bool> {
    let accent = theme::palette(ui).accent;
    let mut choice = None;
    let mut texts = Vec::new();
    if !captured.names.is_empty() {
        texts.push(
            strings
                .captured_for_environment
                .replace("{environment}", &captured.environment)
                .replace("{names}", &captured.names.join(", ")),
        );
    }
    if !captured.collection.is_empty() {
        texts.push(
            strings
                .captured_for_collection
                .replace("{names}", &captured.collection.join(", ")),
        );
    }
    if !captured.global.is_empty() {
        texts.push(
            strings
                .captured_for_global
                .replace("{environment}", &captured.global_environment)
                .replace("{names}", &captured.global.join(", ")),
        );
    }
    let places = [
        !captured.names.is_empty(),
        !captured.collection.is_empty(),
        !captured.global.is_empty(),
    ];
    let save = match places {
        [true, false, false] => strings.save_to_environment,
        [false, true, false] => strings.save_to_collection,
        _ => strings.save,
    };
    egui::Frame::new()
        .fill(accent.gamma_multiply(theme::BADGE_TINT))
        .stroke(egui::Stroke::new(1.0, accent))
        .corner_radius(theme::shape(ui.ctx()).radius_medium)
        .inner_margin(theme::space::M)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(texts.join(" "));
                if ui.button(save).clicked() {
                    choice = Some(true);
                }
                if ui.button(strings.discard_captures).clicked() {
                    choice = Some(false);
                }
            });
        });
    ui.add_space(theme::space::S);
    choice
}

/// Shown over a request whose file changed outside apifast while it had
/// changes not saved. Returns whether to keep them, once the user chooses.
fn conflict_banner(ui: &mut egui::Ui, strings: &Strings) -> Option<bool> {
    let warning = theme::palette(ui).warning;
    let mut choice = None;
    egui::Frame::new()
        .fill(warning.gamma_multiply(theme::BADGE_TINT))
        .stroke(egui::Stroke::new(1.0, warning))
        .corner_radius(theme::shape(ui.ctx()).radius_medium)
        .inner_margin(theme::space::M)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(strings.changed_on_disk).color(warning));
                if ui.button(strings.keep_mine).clicked() {
                    choice = Some(true);
                }
                if ui.button(strings.load_from_disk).clicked() {
                    choice = Some(false);
                }
            });
        });
    ui.add_space(theme::space::S);
    choice
}

/// The top bar: the collection's name, then the environment, its color and
/// the button of the editor. Returns the environment chosen and whether the
/// editor was asked for.
/// The top bar and, for a collection in a git repository, the status bar.
#[expect(
    clippy::type_complexity,
    reason = "closures: an `impl Trait` cannot be named by a type alias on stable"
)]
fn bars<'a>(
    snapshot: &'a Snapshot,
    own_title_bar: bool,
    strings: &'a Strings,
) -> (
    impl FnOnce(&mut egui::Ui) -> (Option<Command>, bool, Option<Action>) + 'a,
    Option<impl FnOnce(&mut egui::Ui) -> bool + 'a>,
) {
    let name = (snapshot.collection.as_ref()).map(|c| c.tree.collection.name.as_str());
    (
        move |ui: &mut egui::Ui| top_bar(ui, (name, own_title_bar), snapshot, strings),
        (snapshot.git.as_ref()).map(|git| move |ui: &mut egui::Ui| status_bar(ui, git, strings)),
    )
}

/// The status bar: the focused collection's branch and how many of its
/// files changed. Returns whether it was clicked, to open the git window.
fn status_bar(ui: &mut egui::Ui, git: &crate::core::GitView, strings: &Strings) -> bool {
    ui.horizontal(|ui| {
        let branch = git.branch.as_deref().unwrap_or(strings.git_detached);
        let text = if git.changes.is_empty() {
            format!("{}: {branch}", strings.git_branch)
        } else {
            let changed = strings.count(&strings.git_changed, git.changes.len(), &[]);
            format!("{}: {branch} · {changed}", strings.git_branch)
        };
        ui.add(egui::Button::new(RichText::new(text).small()).frame(false))
            .on_hover_text(strings.action_git)
            .clicked()
    })
    .inner
}

/// The application's menu: a button that opens Settings, Keyboard
/// shortcuts, Import, About and Quit. Returns the action picked.
fn app_menu(ui: &mut egui::Ui, strings: &Strings) -> Option<Action> {
    let button = ui.add(crate::atoms::MenuButton::new(strings.menu));
    let mut picked = None;
    egui::Popup::menu(&button)
        .align(egui::RectAlign::BOTTOM_END)
        .show(|ui| {
            for (i, action) in [
                Action::Settings,
                Action::Shortcuts,
                Action::Layouts,
                Action::ImportCollection,
                Action::About,
                Action::Quit,
            ]
            .into_iter()
            .enumerate()
            {
                if i == 4 || i == 5 {
                    ui.separator();
                }
                if ui.button(action.label(strings)).clicked() {
                    picked = Some(action);
                    // Also when picked from the keyboard or a screen
                    // reader, without a click of the pointer.
                    ui.close();
                }
            }
        });
    picked
}

/// The top bar: the collection's name, a search that opens the palette,
/// the environment, the application's menu and, when apifast draws the
/// title bar (`own`), the window's buttons, with the rest of the bar
/// moving the window.
fn top_bar(
    ui: &mut egui::Ui,
    (name, own): (Option<&str>, bool),
    snapshot: &Snapshot,
    strings: &Strings,
) -> (Option<Command>, bool, Option<Action>) {
    if own {
        crate::chrome::drag_area(ui);
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(name.unwrap_or("apifast")).strong());
        if name.is_some() && snapshot.vault.master_in_file {
            ui.label(RichText::new(strings.master_in_file).color(theme::palette(ui).warning))
                .on_hover_text(strings.master_in_file_hint);
        }
        let search = ui
            .button(strings.title_search)
            .on_hover_text(strings.action_palette)
            .clicked();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if own {
                crate::chrome::window_controls(ui, strings);
                ui.separator();
            }
            let menu = app_menu(ui, strings).or(search.then_some(Action::Palette));
            if name.is_none() {
                return (None, false, menu);
            }
            let edit = ui
                .button(strings.environments)
                .on_hover_text(strings.edit_environments)
                .clicked();
            let color = (snapshot.environment_files.iter())
                .find(|e| Some(e.name.as_str()) == snapshot.environment.as_deref())
                .and_then(|e| e.color.as_deref());
            let choice = EnvironmentSelector::new(
                &snapshot.environments,
                snapshot.environment.as_deref(),
                strings.no_environment,
                strings.environment,
            )
            .show(ui);
            ui.add(ColorSwatch::new(color));
            let global = global_selector(ui, snapshot, strings);
            let command = choice.map(Command::SelectEnvironment).or(global);
            (command, edit, menu)
        })
        .inner
    })
    .inner
}

/// The workspace's active global environment, when it has any: the
/// command to pick another, once the user changes it.
fn global_selector(ui: &mut egui::Ui, snapshot: &Snapshot, strings: &Strings) -> Option<Command> {
    if snapshot.global_environment_files.is_empty() {
        return None;
    }
    let names: Vec<String> = (snapshot.global_environment_files.iter())
        .map(|e| e.name.clone())
        .collect();
    let color = (snapshot.global_environment_files.iter())
        .find(|e| Some(e.name.as_str()) == snapshot.global_environment.as_deref())
        .and_then(|e| e.color.as_deref());
    ui.add(ColorSwatch::new(color));
    EnvironmentSelector::new(
        &names,
        snapshot.global_environment.as_deref(),
        strings.no_global_environment,
        strings.global_environment,
    )
    .show(ui)
    .map(Command::SelectGlobalEnvironment)
}

/// What the editor of the global environments asks of the core. Their
/// secrets stay on this machine: a value is never shared.
fn global_command(event: EnvironmentEvent) -> Command {
    use crate::core::GlobalCommand;
    Command::GlobalEnvironment(match event {
        EnvironmentEvent::Create(name) => GlobalCommand::Create(name),
        EnvironmentEvent::Rename { from, to } => GlobalCommand::Rename { from, to },
        EnvironmentEvent::Save(environment) => GlobalCommand::Save(Box::new(environment)),
        EnvironmentEvent::Delete(name) => GlobalCommand::Delete(name),
        EnvironmentEvent::Secret {
            environment,
            name,
            value,
            ..
        } => GlobalCommand::Secret {
            environment,
            name,
            value,
        },
        EnvironmentEvent::Reveal { environment, name } => {
            GlobalCommand::Reveal { environment, name }
        }
        EnvironmentEvent::Hide => GlobalCommand::Hide,
        EnvironmentEvent::Forget(orphan) => GlobalCommand::Forget(orphan),
    })
}

fn environment_command(event: EnvironmentEvent) -> Command {
    match event {
        EnvironmentEvent::Create(name) => Command::CreateEnvironment(name),
        EnvironmentEvent::Rename { from, to } => Command::RenameEnvironment { from, to },
        EnvironmentEvent::Save(environment) => Command::SaveEnvironment(Box::new(environment)),
        EnvironmentEvent::Delete(name) => Command::DeleteEnvironment(name),
        EnvironmentEvent::Secret {
            environment,
            name,
            value,
            shared,
        } => Command::Vault(VaultCommand::Set {
            environment,
            name,
            value,
            shared,
        }),
        EnvironmentEvent::Reveal { environment, name } => {
            Command::Vault(VaultCommand::Reveal { environment, name })
        }
        EnvironmentEvent::Hide => Command::Vault(VaultCommand::Hide),
        EnvironmentEvent::Forget(orphan) => Command::Vault(VaultCommand::Forget(orphan)),
    }
}

/// What the sidebar asks for besides the tree and the history.
enum SidebarAsk {
    /// An action, such as creating or opening a collection.
    Action(Action),
    /// Switch to this workspace.
    Workspace(PathBuf),
    /// Create a workspace.
    NewWorkspace,
    /// Open a workspace folder.
    OpenWorkspace,
    /// Rename the active workspace.
    RenameWorkspace,
}

/// The sidebar: the workspace, then its panes, the collections' tree and
/// the focused collection's history (as tabs by default). Returns what the
/// tree reported, with its collection, what was done in the history and
/// what else was asked for.
fn sidebar_area(
    ui: &mut egui::Ui,
    (sidebar, tree, history): (&mut layout::SidebarLayout, &mut TreeView, &mut HistoryView),
    snapshot: &Snapshot,
    strings: &Strings,
) -> (
    Option<(PathBuf, TreeEvent)>,
    Option<HistoryEvent>,
    Option<SidebarAsk>,
) {
    let ask = workspace_header(ui, snapshot, strings);
    ui.add_space(theme::space::S);
    let (mut tree_event, mut history_event) = (None, None);
    let title = |pane| side_title(pane, strings);
    sidebar.show(ui, (&title, strings.pane_take_out), |ui, pane| {
        let (tree_now, history_now) = side_pane(ui, pane, (tree, history), snapshot, strings);
        tree_event = tree_now.or(tree_event.take());
        history_event = history_now.or(history_event.take());
    });
    (tree_event, history_event, ask)
}

/// The title of a pane of the sidebar.
fn side_title(pane: layout::SidePane, strings: &Strings) -> String {
    match pane {
        layout::SidePane::Collections => strings.sidebar_collection,
        layout::SidePane::History => strings.sidebar_history,
    }
    .to_owned()
}

/// What a pane of the sidebar shows: the collections' tree, or the
/// focused collection's history. Returns what each reported.
fn side_pane(
    ui: &mut egui::Ui,
    pane: layout::SidePane,
    (tree, history): (&mut TreeView, &mut HistoryView),
    snapshot: &Snapshot,
    strings: &Strings,
) -> (Option<(PathBuf, TreeEvent)>, Option<HistoryEvent>) {
    let muted = theme::palette(ui).text_muted;
    match pane {
        layout::SidePane::History => {
            if let Some(collection) = &snapshot.collection {
                let name = &collection.tree.collection.name;
                let text = fill(strings.history_of, &[("name", name)]);
                ui.label(RichText::new(text).color(muted));
            }
            (None, history.show(ui, &snapshot.history, now_ms(), strings))
        }
        layout::SidePane::Collections if snapshot.collections.is_empty() => {
            ui.label(RichText::new(strings.no_collection).color(muted));
            (None, None)
        }
        layout::SidePane::Collections => {
            let focused = snapshot.collection.as_ref().map(|c| c.root.as_path());
            let selected = snapshot.active.as_ref();
            let tree_event = tree.show(
                ui,
                &snapshot.collections,
                snapshot.version,
                (selected, focused),
                strings,
            );
            (tree_event, None)
        }
    }
}

/// The workspace selector and the buttons that create or open a
/// collection. Returns what was asked for.
fn workspace_header(
    ui: &mut egui::Ui,
    snapshot: &Snapshot,
    strings: &Strings,
) -> Option<SidebarAsk> {
    let mut ask = None;
    let active = snapshot.workspace.as_ref();
    let current = active.map_or("", |w| w.name.as_str());
    let response = egui::ComboBox::from_id_salt("workspace")
        .selected_text(RichText::new(current).strong())
        .width(ui.available_width() - theme::space::S)
        .show_ui(ui, |ui| {
            for workspace in &snapshot.workspaces {
                let is_active = active.is_some_and(|a| a.folder == workspace.folder);
                let item = ui
                    .selectable_label(is_active, workspace.name.as_str())
                    .on_hover_text(workspace.folder.display().to_string());
                if item.clicked() && !is_active {
                    ask = Some(SidebarAsk::Workspace(workspace.folder.clone()));
                }
            }
            ui.separator();
            if ui.button(strings.new_workspace).clicked() {
                ask = Some(SidebarAsk::NewWorkspace);
            }
            if ui.button(strings.open_workspace).clicked() {
                ask = Some(SidebarAsk::OpenWorkspace);
            }
            if ui.button(strings.rename_workspace).clicked() {
                ask = Some(SidebarAsk::RenameWorkspace);
            }
        });
    response.response.accessible_name(strings.workspace);
    ui.horizontal(|ui| {
        use crate::atoms::{Icon, IconButton};
        for (icon, name, action) in [
            (Icon::Plus, strings.new_collection, Action::NewCollection),
            (
                Icon::Folder,
                strings.open_collection,
                Action::OpenCollection,
            ),
            (
                Icon::Import,
                strings.import_collection_action,
                Action::ImportCollection,
            ),
        ] {
            if ui.add(IconButton::new(icon, name)).clicked() {
                ask = Some(SidebarAsk::Action(action));
            }
        }
    });
    ask
}

/// The error and the notice, if any. A folder without a collection gets a
/// button to create one there: returns that folder when pressed.
fn messages(
    ui: &mut egui::Ui,
    snapshot: &Snapshot,
    notice: Option<&str>,
    strings: &Strings,
) -> Option<PathBuf> {
    let palette = theme::palette(ui);
    for (message, color) in [
        (snapshot.error.as_deref(), palette.danger),
        (notice, palette.warning),
    ] {
        if let Some(message) = message {
            ui.label(RichText::new(message).color(color));
            ui.add_space(theme::space::M);
        }
    }
    let folder = snapshot.missing_collection.as_ref()?;
    (snapshot.error.is_some() && ui.button(strings.create_here).clicked()).then(|| folder.clone())
}

/// The command of what the collection dialogs asked for.
fn collection_command(request: CollectionRequest) -> Command {
    match request {
        CollectionRequest::Open(folder) => Command::OpenCollection(folder),
        CollectionRequest::Create { folder, name } => Command::CreateCollection { folder, name },
        CollectionRequest::OpenWorkspace(folder) => Command::OpenWorkspace(folder),
        CollectionRequest::CreateWorkspace { folder, name } => {
            Command::CreateWorkspace { folder, name }
        }
        CollectionRequest::RenameWorkspace(name) => Command::RenameWorkspace(name),
    }
}

/// The current time, in milliseconds since the Unix epoch.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// What the screen says about an export: where it went, and what was not
/// kept (the first few), or why it failed.
fn exported_text(exported: &crate::core::Exported, strings: &Strings) -> String {
    use std::fmt::Write as _;
    /// How many of the warnings are named; the rest are counted.
    const NAMED: usize = 3;
    let warnings = match &exported.result {
        Ok(warnings) => warnings,
        Err(why) => return format!("{} {why}", strings.export_failed),
    };
    let mut text = fill(strings.exported_to, &[("file", &exported.file.display())]);
    if exported.environments > 0 {
        let beside = strings.count(&strings.exported_environments, exported.environments, &[]);
        let _ = write!(text, " ({beside})");
    }
    text.push('.');
    if !warnings.is_empty() {
        let named: Vec<String> = (warnings.iter().take(NAMED))
            .map(|w| {
                if w.at.is_empty() {
                    w.message.say(strings)
                } else {
                    format!("{}: {}", w.at, w.message.say(strings))
                }
            })
            .collect();
        let _ = write!(text, " {} {}", strings.export_not_kept, named.join("; "));
        if warnings.len() > NAMED {
            let _ = write!(text, " (+{})", warnings.len() - NAMED);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use apifast_domain::{Origin, Variable, VariableValue, resolve_variables};

    use super::*;
    use crate::strings::EN;

    #[test]
    fn hints_hide_secrets_and_name_folders() {
        let folder = [Variable::text("resource", "users")];
        let env = [
            Variable::text("host", "http://x"),
            Variable {
                value: Some(VariableValue::text("s3cr3t")),
                ..Variable::secret("token")
            },
        ];
        let context = TabContext {
            variables: resolve_variables(vec![
                (Origin::Environment("local".into()), &env[..]),
                (Origin::Folder(0), &folder[..]),
            ]),
            folders: vec!["Users".into()],
            revision: 1,
            ..TabContext::default()
        };
        let hints = hints(&context, &EN);
        assert_eq!(hints["host"].origin, "Environment local");
        assert_eq!(hints["resource"].origin, "Folder Users");
        assert_eq!(hints["token"].value, EN.secret_hidden);
        assert!(hints.values().all(|h| !h.value.contains("s3cr3t")));
    }

    #[test]
    fn hints_tell_a_value_a_script_set_from_a_captured_one() {
        let runtime = [Variable::text("seen", "yes"), Variable::text("id", "7")];
        let context = TabContext {
            variables: resolve_variables(vec![(Origin::Runtime, &runtime[..])]),
            scripted: ["seen".to_owned()].into(),
            revision: 1,
            ..TabContext::default()
        };
        let hints = hints(&context, &EN);
        assert_eq!(hints["seen"].origin, EN.origin_script);
        assert_eq!(hints["seen"].value, "yes");
        assert_eq!(hints["id"].origin, EN.origin_runtime);
    }

    #[test]
    fn an_export_says_where_it_went_and_what_was_not_kept() {
        use apifast_app::ImportWarning;

        use crate::core::Exported;
        use crate::strings::EN;

        let warning = |at: &str| ImportWarning::new(at, apifast_app::ImportNote::TagsNotExported);
        let mut exported = Exported {
            id: 1,
            file: "/tmp/shop.json".into(),
            environments: 2,
            result: Ok(vec![warning(""), warning("a"), warning("b"), warning("c")]),
        };
        assert_eq!(
            exported_text(&exported, &EN),
            "Exported to /tmp/shop.json (+2 environments next to it). Not kept: its tags are not exported; a: its tags are not exported; b: its tags are not exported (+1)"
        );
        exported.result = Err("disk full".into());
        assert_eq!(exported_text(&exported, &EN), "Cannot export: disk full");
    }
}
