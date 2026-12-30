use gtk4::{glib, subclass::prelude::*};

use crate::screenshot::Screenshot;

glib::wrapper! {
    pub struct RowData(ObjectSubclass<underlying::RowData>);
}

impl RowData {
    pub fn new(screenshot: Screenshot) -> Self {
        let Screenshot {
            path, time, url, ..
        } = screenshot;
        Self::new_from_components(path, time.unwrap(), url)
    }

    pub fn new_from_components(path: Option<String>, time: String, url: Option<String>) -> Self {
        glib::Object::builder()
            .property("path", path)
            .property("time", time)
            .property("url", url)
            .build()
    }

    pub fn set_context_menu(&self, menu: gtk4::PopoverMenu) {
        self.imp().context_menu.replace(Some(menu));
    }

    pub fn context_menu(&self) -> Option<gtk4::PopoverMenu> {
        self.imp().context_menu.borrow().clone()
    }
}

mod underlying {
    use std::{cell::RefCell, marker::PhantomData};

    use gtk4::{
        gio,
        glib::{self, Properties, prelude::*, subclass::prelude::*},
    };

    #[derive(Default, Debug, Properties)]
    #[properties(wrapper_type = super::RowData)]
    pub struct RowData {
        #[property(get, set, default_value = None)]
        pub(super) path: RefCell<Option<String>>,
        #[property(get, set, default_value = "")]
        pub(super) time: RefCell<String>,
        #[property(get, set, default_value = None)]
        pub(super) url: RefCell<Option<String>>,
        #[property(get = Self::get_file)]
        file: PhantomData<Option<gio::File>>,

        /// We need to keep the context menu here because creating context menus on every right click
        /// behaves strangely
        pub(super) context_menu: RefCell<Option<gtk4::PopoverMenu>>,
    }

    impl RowData {
        fn get_file(&self) -> Option<gio::File> {
            self.path.borrow().as_ref().map(gio::File::for_path)
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RowData {
        const NAME: &'static str = "KcshotRowData";
        type ParentType = glib::Object;
        type Type = super::RowData;
    }

    #[glib::derived_properties]
    impl ObjectImpl for RowData {}
}
