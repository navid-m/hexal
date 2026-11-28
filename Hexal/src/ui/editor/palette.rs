//! Command palette.
//!
//! SPDX-License-Identifier: GPL-3.0-only
//! (C) Navid Momtahen - 2026

use super::*;

impl Editor {
    pub(super) fn open_palette(&mut self) {
        self.rebuild_palette_commands();
        self.open_picker(PickerKind::Palette);
    }

    fn rebuild_palette_commands(&mut self) {
        self.palette_commands.clear();

        self.add_palette_command(
            "Open file picker",
            "Search the workspace and open a file.",
            PaletteAction::OpenFiles,
        );
        self.add_palette_command(
            "Search across files",
            "Search file contents in the workspace.",
            PaletteAction::SearchFiles,
        );
        self.add_palette_command(
            "Open active .hexcfg",
            "Open the active Hexal configuration, creating it with the default schema when missing.",
            PaletteAction::OpenConfig,
        );
        self.add_palette_command(
            "Open Hexal log",
            "Open ~/.hexal/hexal.log to inspect startup, plugin, LSP and formatter messages.",
            PaletteAction::OpenLog,
        );
        self.add_palette_command(
            "Open ~/.hexal directory",
            "Browse the Hexal home directory in the file picker.",
            PaletteAction::OpenHexalHome,
        );
        self.add_palette_command(
            "Open installation directory",
            "Browse the directory containing the Hexal executable.",
            PaletteAction::OpenInstallationDirectory,
        );
        self.add_palette_command(
            "Open themes directory",
            "Browse the active theme directory.",
            PaletteAction::OpenThemesDirectory,
        );
        self.add_palette_command(
            "Go to line",
            "Jump to a line number in the current buffer.",
            PaletteAction::GotoLine,
        );
        self.add_palette_command(
            "Detect document indentation",
            "Infer tabs or spaces and the indent width from the current buffer.",
            PaletteAction::DetectIndentation,
        );
        self.add_palette_command(
            "Open theme selector",
            "Search and preview installed themes.",
            PaletteAction::OpenThemes,
        );
        self.add_palette_command(
            "Reload configuration",
            "Reload .hexcfg, grammars, themes and language servers.",
            PaletteAction::ReloadConfiguration,
        );
        self.add_palette_command(
            "Reload all files",
            "Reload open files from disk and hard-refresh the interface.",
            PaletteAction::ReloadAllFiles,
        );
        self.add_palette_command(
            "Toggle sidebar",
            "Show or hide the file sidebar.",
            PaletteAction::ToggleSidebar,
        );
        self.add_palette_command(
            "Toggle ignored files",
            "Show or hide files matched by .gitignore or .vnexclude in the sidebar and pickers.",
            PaletteAction::ToggleGitIgnored,
        );
        self.add_palette_command(
            "Toggle diff lines",
            "Show or hide added, deleted and modified line markers in the gutter.",
            PaletteAction::ToggleDiffLines,
        );
        self.add_palette_command(
            "Toggle search match case",
            "Make all searches case-sensitive or case-insensitive.",
            PaletteAction::ToggleSearchMatchCase,
        );
        self.add_palette_command(
            "Split pane vertically",
            "Create a new pane to the right of the focused pane.",
            PaletteAction::SplitPaneVertical,
        );
        self.add_palette_command(
            "Split pane horizontally",
            "Create a new pane below the focused pane.",
            PaletteAction::SplitPaneHorizontal,
        );
        self.add_palette_command(
            "Close current buffer pane",
            "Close the focused pane; use :q or :q! when only one remains.",
            PaletteAction::ClosePane,
        );
        self.add_palette_command(
            "Format document",
            "Format the current buffer with its language formatter.",
            PaletteAction::FormatDocument,
        );
        self.add_palette_command(
            "LSP: Show hover",
            "Show language-server hover information at the cursor.",
            PaletteAction::Hover,
        );
        self.add_palette_command(
            "LSP: Go to definition",
            "Jump to the definition of the symbol under the cursor.",
            PaletteAction::GoToDefinition,
        );
        self.add_palette_command(
            "LSP: Code actions",
            "List code actions at the cursor.",
            PaletteAction::CodeActions,
        );
        self.add_palette_command(
            "LSP: Document symbols",
            "Pick a symbol from the current document.",
            PaletteAction::DocumentSymbols,
        );
        self.add_palette_command(
            "LSP: Document diagnostics",
            "Show diagnostics for the current document.",
            PaletteAction::DocumentDiagnostics,
        );
        self.add_palette_command(
            "LSP: Workspace diagnostics",
            "Show diagnostics for the whole workspace.",
            PaletteAction::WorkspaceDiagnostics,
        );
        self.add_palette_command(
            "Clean trailing whitespace",
            "Remove trailing spaces and tabs from every line.",
            PaletteAction::CleanWhitespace,
        );
        self.add_palette_command(
            "Save file",
            "Write the current buffer to disk.",
            PaletteAction::Save,
        );
        self.add_palette_command(
            "Save and quit",
            "Write the current buffer, then quit.",
            PaletteAction::SaveAndQuit,
        );
        self.add_palette_command(
            "Reload themes",
            "Reload installed themes from disk.",
            PaletteAction::ReloadThemes,
        );
        self.add_palette_command(
            "Manage plugins",
            "Enable or disable installed plugins and inspect their details.",
            PaletteAction::ManagePlugins,
        );
        if self.config.startup_benchmarker {
            self.add_palette_command(
                "Show startup benchmark",
                "Inspect startup and plugin load/unload timings.",
                PaletteAction::ShowStartupBenchmark,
            );
        }
        self.add_palette_command(
            "Show key help",
            "Show a short reminder of the available keys.",
            PaletteAction::ShowHelp,
        );
        self.add_palette_command(
            "About Hexal",
            "Show the Hexal title, author and ASCII branding.",
            PaletteAction::About,
        );
        self.add_palette_command(
            "Show current path",
            "Show the current buffer's absolute path.",
            PaletteAction::ShowPath,
        );
        self.add_palette_command(
            "Show LSP debug log",
            "Inspect recent language-server traffic and client state.",
            PaletteAction::LspDebug,
        );
        self.add_palette_command(
            "Show debug variables",
            "Show scopes, local/global variables and watch expressions while stopped.",
            PaletteAction::DebugVariables,
        );
        self.add_palette_command(
            "Quit",
            "Quit Hexal; unsaved changes are confirmed first.",
            PaletteAction::Quit,
        );

        let plugin_commands = self.plugin_command_names();
        for name in plugin_commands {
            let description = self
                .plugins
                .as_ref()
                .and_then(|manager| manager.command_description(&name))
                .unwrap_or_else(|| format!("Run the plugin command :{name}"));
            self.palette_commands.push(PaletteCommand {
                title: format!("Plugin: {name}"),
                description,
                action: PaletteAction::Plugin(name),
            });
        }
    }

    fn add_palette_command(&mut self, title: &str, description: &str, action: PaletteAction) {
        self.palette_commands.push(PaletteCommand {
            title: title.to_string(),
            description: description.to_string(),
            action,
        });
    }

    pub(super) fn run_palette_command(&mut self, index: usize) {
        let Some(action) = self
            .palette_commands
            .get(index)
            .map(|command| command.action.clone())
        else {
            return;
        };

        match action {
            PaletteAction::OpenFiles => self.open_picker(PickerKind::Files),
            PaletteAction::SearchFiles => self.open_picker(PickerKind::Search),
            PaletteAction::OpenConfig => self.open_config_file(),
            PaletteAction::OpenLog => self.open_log_file(),
            PaletteAction::OpenHexalHome => self.open_hexal_home_directory(),
            PaletteAction::OpenInstallationDirectory => self.open_installation_directory(),
            PaletteAction::OpenThemesDirectory => self.open_themes_directory(),
            PaletteAction::GotoLine => self.open_goto_prompt(),
            PaletteAction::OpenThemes => self.open_picker(PickerKind::Themes),
            PaletteAction::DetectIndentation => self.auto_detect_indentation(true),
            PaletteAction::ReloadConfiguration => self.reload_configuration(),
            PaletteAction::ReloadAllFiles => self.reload_all(false),
            PaletteAction::ToggleSidebar => self.toggle_sidebar(),
            PaletteAction::ToggleGitIgnored => self.toggle_git_ignored(),
            PaletteAction::ToggleDiffLines => self.toggle_diff_lines(),
            PaletteAction::ToggleSearchMatchCase => self.toggle_search_match_case(),
            PaletteAction::SplitPaneVertical => self.split_pane(PaneSplitOrientation::Vertical),
            PaletteAction::SplitPaneHorizontal => self.split_pane(PaneSplitOrientation::Horizontal),
            PaletteAction::ClosePane => self.close_current_buffer(),
            PaletteAction::FormatDocument => self.format_current_document(false),
            PaletteAction::Hover => self.show_hover(),
            PaletteAction::GoToDefinition => self.go_to_definition(),
            PaletteAction::CodeActions => self.show_code_actions(),
            PaletteAction::DocumentSymbols => self.show_document_symbols(),
            PaletteAction::DocumentDiagnostics => self.show_problems(false),
            PaletteAction::WorkspaceDiagnostics => self.show_problems(true),
            PaletteAction::CleanWhitespace => self.trim_trailing_whitespace(),
            PaletteAction::Save => {
                self.save_document(None);
            }
            PaletteAction::SaveAndQuit => {
                if self.save_document(None) {
                    self.running = false;
                }
            }
            PaletteAction::ReloadThemes => self.reload_themes(),
            PaletteAction::ManagePlugins => self.open_plugin_manager(),
            PaletteAction::ShowStartupBenchmark => self.open_startup_benchmark(),
            PaletteAction::ShowHelp => {
                self.help.open();
                self.force_full_redraw = true;
                self.clear_message();
            }
            PaletteAction::About => self.open_about(),
            PaletteAction::ShowPath => self.show_current_path(),
            PaletteAction::LspDebug => self.open_lsp_debug(),
            PaletteAction::DebugVariables => self.toggle_debug_variables(),
            PaletteAction::Quit => self.request_quit(false),
            PaletteAction::Plugin(name) => {
                if !self.try_lua_command(&name) {
                    self.set_error(&format!("plugin command ':{name}' is not available"));
                }
            }
        }
    }

    pub(super) fn toggle_git_ignored(&mut self) {
        self.sidebar.show_git_ignored = !self.sidebar.show_git_ignored;
        self.command_files = None;
        self.cancel_picker_work();
        self.picker.files_loaded = false;
        self.picker.files = Arc::new(Vec::new());
        self.picker.items.clear();
        self.picker.total = 0;
        self.picker.selected = 0;
        self.picker.top = 0;
        self.picker.status = None;
        self.sidebar.refresh(None);
        self.force_full_redraw = true;
        self.persist_display_settings();
        self.set_message(if self.sidebar.show_git_ignored {
            "Showing ignored files"
        } else {
            "Hiding ignored files"
        });
    }

    pub(super) fn toggle_diff_lines(&mut self) {
        self.sidebar.show_modified = !self.sidebar.show_modified;
        self.sidebar.refresh(None);
        self.refresh_git_diff();
        self.force_full_redraw = true;
        self.persist_display_settings();
        self.set_message(if self.sidebar.show_modified {
            "Showing version-control markers"
        } else {
            "Hiding version-control markers"
        });
    }

    pub(super) fn reload_configuration(&mut self) {
        let (config, config_error) = Config::load_default();
        self.config = config;
        self.sidebar.show_modified = self.config.show_diff_lines;
        self.sidebar.show_git_ignored = self.config.show_git_ignored;
        self.word_wrap = self.config.word_wrap;
        self.left_column = 0;
        crate::util::startup_benchmark::set_enabled(self.config.startup_benchmarker);
        if !self.config.startup_benchmarker {
            self.benchmark_visible = false;
            self.benchmark_top = 0;
        }
        self.refresh_git_diff();
        self.command_files = None;
        self.cancel_picker_work();
        self.picker.files_loaded = false;
        self.picker.files = Arc::new(Vec::new());
        self.picker.items.clear();
        self.picker.total = 0;
        self.picker.selected = 0;
        self.picker.top = 0;
        self.picker.status = None;
        self.search_match_case = self.config.search_match_case_enabled;
        self.languages = Registry::load();
        self.refresh_language();
        self.reload_themes();
        self.restart_lsp_for_buffer();
        self.fire_plugin_buffer_event("buffer_opened");
        self.apply_debug_adapter_configuration();
        self.sidebar.refresh(None);
        self.force_full_redraw = true;
        if !config_error.is_empty() {
            self.set_error(&format!("config: {config_error}"));
        } else if let Some(error) = self.languages.errors().first() {
            self.set_error(&format!("grammar: {error}"));
        } else {
            self.set_message("Reloaded configuration, grammars, themes and language servers.");
        }
    }

    pub(super) fn open_config_file(&mut self) {
        match Config::ensure_default_file() {
            Ok(path) => {
                self.request_open(&path.to_string_lossy(), 0, 0, false);
            }
            Err(error) => self.set_error(&format!("config: {error}")),
        }
    }

    pub(super) fn open_log_file(&mut self) {
        let directory = crate::core::config::hexal_home_directory();
        if let Err(error) = std::fs::create_dir_all(&directory) {
            self.set_error(&format!("cannot open Hexal log: {error}"));
            return;
        }
        let path = crate::util::log::path();
        if !path.exists() {
            if let Err(error) = std::fs::write(&path, b"") {
                self.set_error(&format!("cannot open Hexal log: {error}"));
                return;
            }
        }
        self.request_open(&path.to_string_lossy(), 0, 0, false);
    }

    fn open_hexal_home_directory(&mut self) {
        let directory = crate::core::config::hexal_home_directory();
        if let Err(error) = std::fs::create_dir_all(&directory) {
            self.set_error(&format!("cannot open ~/.hexal: {error}"));
            return;
        }
        self.open_file_picker_at(directory);
    }

    fn open_installation_directory(&mut self) {
        match std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(Path::to_path_buf))
        {
            Some(directory) => self.open_file_picker_at(directory),
            None => self.set_error("cannot resolve the installation directory"),
        }
    }

    fn open_themes_directory(&mut self) {
        match crate::ui::theme::theme_directory() {
            Some(directory) => self.open_file_picker_at(directory),
            None => self.set_error("cannot resolve the themes directory"),
        }
    }

    pub(super) fn persist_display_settings(&mut self) {
        let path = self.config.source_path.clone();
        if let Err(error) = Config::update_display_settings(
            &path,
            self.sidebar.show_modified,
            self.sidebar.show_git_ignored,
            self.search_match_case,
        ) {
            self.set_error(&format!("config: {error}"));
        }
    }

    fn show_current_path(&mut self) {
        match &self.doc.path {
            Some(path) => {
                let absolute = std::fs::canonicalize(path)
                    .map(|path| path.to_string_lossy().into_owned())
                    .unwrap_or_else(|_| path.clone());
                self.set_message(&absolute);
            }
            None => self.set_message("[No Name]"),
        }
    }
}
