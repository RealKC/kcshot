use gtk4::{gio, glib};
use kcshot_history::HistoryModel;

use crate::kcshot::KCShot;

glib::wrapper! {
    pub struct AppWindow(ObjectSubclass<underlying::AppWindow>)
        @extends gtk4::Widget, adw::Window, gtk4::ApplicationWindow, adw::ApplicationWindow,
        @implements gtk4::ConstraintTarget, gtk4::Buildable, gtk4::Accessible,
                    gtk4::ShortcutManager, gtk4::Root, gtk4::Native, gtk4::Window, gio::ActionMap, gio::ActionGroup;
}

impl AppWindow {
    pub fn new(app: &KCShot, history_model: &HistoryModel) -> Self {
        glib::Object::builder()
            .property("application", app)
            .property("history-model", history_model)
            .build()
    }
}

mod underlying {
    use std::{cell::RefCell, process::Command};

    use adw::{
        prelude::AdwDialogExt,
        subclass::{prelude::AdwApplicationWindowImpl, window::AdwWindowImpl},
    };
    use gtk4::{
        CompositeTemplate, gdk, gio,
        glib::{self, Properties, clone},
        prelude::*,
        subclass::{application_window::ApplicationWindowImpl, prelude::*},
    };
    use kcshot_data::settings::Settings;
    use kcshot_history::{HistoryModel, RowData};

    use crate::{
        editor::EditorWindow,
        ext::DisposeExt,
        history::{self, HistoryGrid},
        kcshot::KCShot,
        settings_window::SettingsWindow,
    };

    #[derive(Debug, Properties, CompositeTemplate)]
    #[properties(wrapper_type = super::AppWindow)]
    #[template(file = "src/appwindow.blp")]
    pub struct AppWindow {
        #[property(get, set, construct_only)]
        history_model: RefCell<HistoryModel>,

        #[template_child]
        history_button: TemplateChild<gtk4::Button>,

        settings: Settings,
    }

    impl Default for AppWindow {
        fn default() -> Self {
            Self {
                history_model: Default::default(),
                history_button: Default::default(),
                settings: Settings::open(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for AppWindow {
        const NAME: &'static str = "KCShotAppWindow";
        type Type = super::AppWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            HistoryGrid::static_type();

            klass.set_css_name("kcshot-app-window");

            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for AppWindow {
        fn constructed(&self) {
            self.parent_constructed();

            self.settings
                .bind_is_history_enabled(&self.history_button.get(), "visible")
                .build();

            self.setup_actions();
        }

        fn dispose(&self) {
            self.obj().dispose_children();
        }
    }

    impl WindowImpl for AppWindow {}
    impl AdwWindowImpl for AppWindow {}

    #[gtk4::template_callbacks]
    impl AppWindow {
        fn setup_actions(&self) {
            let window = self.obj();

            // Add action "close" to `window` taking no parameter
            let action_preferences = gio::ActionEntry::builder("settings")
                .activate(clone!(
                    #[weak]
                    window,
                    move |_, _, _| {
                        SettingsWindow::default()
                            .present(Some(window.upcast_ref::<gtk4::Widget>()));
                    }
                ))
                .build();

            let actions = gio::SimpleActionGroup::new();
            actions.add_action_entries([action_preferences]);
            window.insert_action_group("app", Some(&actions));
        }

        #[template_callback]
        fn on_capture_clicked(&self, _: &gtk4::Button) {
            let editing_starts_with_cropping = self.settings.editing_starts_with_cropping();
            EditorWindow::show(KCShot::the().upcast_ref(), editing_starts_with_cropping);
        }

        #[template_callback]
        fn on_screenshots_folder_clicked(&self, _: &gtk4::Button) {
            let res = Command::new("xdg-open")
                .arg(KCShot::screenshot_folder())
                .spawn();
            if let Err(why) = res {
                tracing::error!("Failed to spawn xdg-open: {why}");
            }
        }

        #[template_callback]
        fn on_history_clicked(&self, _: &gtk4::Button) {
            tracing::error!("TODO: Implement history button");
        }

        #[template_callback]
        fn on_quit_clicked(&self, _: &gtk4::Button) {
            KCShot::the().quit();
        }
    }

    impl WidgetImpl for AppWindow {}
    impl AdwApplicationWindowImpl for AppWindow {}
    impl ApplicationWindowImpl for AppWindow {}
}
