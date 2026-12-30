use gtk4::glib;

glib::wrapper! {
    pub struct HistoryGrid(ObjectSubclass<underlying::HistoryGrid>)
        @extends gtk4::Widget,
        @implements gtk4::ConstraintTarget, gtk4::Buildable, gtk4::Accessible,
                    gtk4::ShortcutManager;
}

impl Default for HistoryGrid {
    fn default() -> Self {
        glib::Object::new()
    }
}

mod underlying {
    use std::cell::RefCell;

    use adw::subclass::prelude::*;
    use gtk4::{
        CompositeTemplate, gdk,
        glib::{self, Properties},
        prelude::*,
    };
    use kcshot_data::settings::Settings;
    use kcshot_history::{HistoryModel, RowData};

    use crate::{ext::DisposeExt, history};

    #[derive(Debug, Default, CompositeTemplate, Properties)]
    #[template(file = "src/history/grid.blp")]
    #[properties(wrapper_type = super::HistoryGrid)]
    pub struct HistoryGrid {
        #[property(get, set)]
        history_model: RefCell<HistoryModel>,

        #[template_child]
        stack: TemplateChild<gtk4::Stack>,
        #[template_child]
        image_grid: TemplateChild<gtk4::GridView>,
        #[template_child]
        selection_model: TemplateChild<gtk4::SingleSelection>,

        settings: Settings,

        history_enabled_changed_signal_id: RefCell<Option<glib::SignalHandlerId>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for HistoryGrid {
        const NAME: &'static str = "KCShotHistoryGrid";
        type Type = super::HistoryGrid;
        type ParentType = gtk4::Widget;

        fn class_init(klass: &mut Self::Class) {
            RowData::static_type();

            klass.set_css_name("kcshot-history-grid");

            klass.bind_template();
            klass.bind_template_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for HistoryGrid {
        fn constructed(&self) {
            self.parent_constructed();

            let is_history_enabled = self.settings.is_history_enabled();
            if is_history_enabled {
                self.stack.set_visible_child_name("image-grid");
            } else {
                self.stack.set_visible_child_name("message");
            }

            // self.image_grid
            //     .get()
            //     .set_factory(Some(&build_item_factory(self.selection_model.get())));

            let handler_id = self
                .settings
                .connect_is_history_enabled_changed(glib::clone!(
                    #[strong(rename_to = stack)]
                    self.stack,
                    move |settings| {
                        if settings.is_history_enabled() {
                            stack.set_visible_child_name("image-grid");
                        } else {
                            stack.set_visible_child_name("message");
                        }
                    }
                ));

            *self.history_enabled_changed_signal_id.borrow_mut() = Some(handler_id);
        }

        fn dispose(&self) {
            self.obj().dispose_children();

            if let Some(id) = self.history_enabled_changed_signal_id.take() {
                self.settings.disconnect(id);
            }
        }
    }

    #[gtk4::template_callbacks]
    impl HistoryGrid {
        #[template_callback]
        fn on_context_menu(&self, _: i32, x: f32, y: f32, list_item: gtk4::ListItem) {
            let object = list_item
                .item()
                .and_downcast::<RowData>()
                .expect("The item has to exist and be a RowData");

            self.selection_model.set_selected(list_item.position());

            if let Some(context_menu) = object.context_menu() {
                context_menu.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                context_menu.popup();
            } else {
                let picture = list_item
                    .child()
                    .and_downcast::<gtk4::Picture>()
                    .expect("The child has to exist and it should be a gtk4::Picture");

                let context_menu = history::context_menu(object.clone(), picture.upcast_ref());
                context_menu.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                context_menu.popup();
                object.set_context_menu(context_menu);
            }
        }
    }

    fn build_item_factory(model: gtk4::SingleSelection) -> gtk4::SignalListItemFactory {
        let factory = gtk4::SignalListItemFactory::new();

        factory.connect_setup(|_this, list_item| {
            let picture = gtk4::Picture::builder()
                .height_request(400)
                .width_request(300)
                .build();

            let list_item = list_item.downcast_ref::<gtk4::ListItem>().unwrap();
            list_item.set_child(Some(&picture));
        });

        factory.connect_bind(move |_this, list_item| {
            let list_item = list_item.downcast_ref::<gtk4::ListItem>().unwrap();
            let object = list_item
                .item()
                .and_downcast::<RowData>()
                .expect("The item has to exist and be a RowData");

            let picture = list_item
                .child()
                .and_downcast::<gtk4::Picture>()
                .expect("The child has to exist and it should be a gtk4::Picture");

            let mouse = gtk4::GestureClick::builder()
                .button(gdk::BUTTON_SECONDARY)
                .build();
            mouse.connect_released(glib::clone!(
                #[strong]
                list_item,
                #[strong]
                model,
                #[strong]
                picture,
                #[strong]
                object,
                move |_, _, x, y| {
                    model.set_selected(list_item.position());

                    if let Some(context_menu) = object.context_menu() {
                        context_menu
                            .set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                        context_menu.popup();
                    } else {
                        let context_menu =
                            history::context_menu(object.clone(), picture.upcast_ref());
                        context_menu
                            .set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                        context_menu.popup();
                        object.set_context_menu(context_menu);
                    }
                }
            ));
            picture.add_controller(mouse);

            if let Some(path) = object.path() {
                picture.set_filename(Some(&path));
            }
        });

        factory
    }

    impl WidgetImpl for HistoryGrid {}
}
