//! `CachedScene` - a widget that resamples a cached `MemoryTexture`
//! under a per-frame transform, with a live overlay pass on top.
//!
//! The app rasterizes its static content once into an owned pixel
//! buffer and hands it to [`CachedScene::set_content`]; per frame it
//! only pushes the affine mapping texture pixels into widget space
//! via [`CachedScene::set_transform`] - a GPU resample, no re-raster.
//! [`CachedScene::set_overlay`] installs the live pass drawn over the
//! texture in widget space (anchors, hints, selection chrome).
//!
//! Cache keys, raster scheduling and frame pacing stay with the app -
//! the widget knows neither what it displays nor when it should be
//! re-rastered. `set_content` uploads zero-copy; with a
//! [`SparePool`](smearor_commons_buffer::SparePool) attached, spent
//! buffers park for reuse once the texture drops them.

use gtk4::Snapshot;
use gtk4::cairo::ImageSurfaceDataOwned;
use gtk4::gdk::MemoryFormat;
use gtk4::gdk::MemoryTexture;
use gtk4::glib;
use gtk4::glib::subclass::types::ObjectSubclassIsExt;
use gtk4::graphene::Rect;
use gtk4::gsk::Transform;
use gtk4::prelude::WidgetExt;
use smearor_commons_buffer::SpareEntry;
use smearor_commons_buffer::SparePool;
use smearor_commons_buffer::Stride;
use smearor_commons_buffer::memory_texture_from_owned;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

mod imp {
    use super::*;
    use gtk4::prelude::*;
    use gtk4::subclass::prelude::*;

    /// The live overlay pass signature: snapshot + the current
    /// texture-px -> widget-px transform.
    type Overlay = Rc<dyn Fn(&Snapshot, &Transform)>;

    /// State held by the widget.
    pub struct CachedSceneImp {
        /// The cached content texture - `None` until `set_content`.
        pub content: RefCell<Option<MemoryTexture>>,
        /// The affine mapping texture pixels into widget space.
        pub transform: RefCell<Transform>,
        /// The live pass drawn over the content, in widget space.
        pub overlay: RefCell<Option<Overlay>>,
        /// The pool spent content buffers park in on drop.
        pub spare: RefCell<Option<SparePool<ImageSurfaceDataOwned>>>,
        /// The format `set_content` uploads (`B8g8r8a8Premultiplied`
        /// is cairo `Argb32` on little-endian).
        pub format: Cell<MemoryFormat>,
    }

    impl Default for CachedSceneImp {
        fn default() -> Self {
            Self {
                content: RefCell::new(None),
                transform: RefCell::new(Transform::new()),
                overlay: RefCell::new(None),
                spare: RefCell::new(None),
                format: Cell::new(MemoryFormat::B8g8r8a8Premultiplied),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for CachedSceneImp {
        const NAME: &'static str = "SmearorCachedScene";
        type Type = super::CachedScene;
        type ParentType = gtk4::Widget;
    }

    impl ObjectImpl for CachedSceneImp {}

    impl WidgetImpl for CachedSceneImp {
        fn snapshot(&self, snapshot: &Snapshot) {
            let transform = self.transform.borrow().clone();
            {
                let content = self.content.borrow();
                if let Some(texture) = content.as_ref() {
                    snapshot.save();
                    snapshot.transform(Some(&transform));
                    let bounds = Rect::new(0.0, 0.0, texture.width() as f32, texture.height() as f32);
                    snapshot.append_texture(texture, &bounds);
                    snapshot.restore();
                }
            }
            if let Some(overlay) = self.overlay.borrow().clone() {
                overlay(snapshot, &transform);
            }
        }
    }
}

glib::wrapper! {
    /// The cached-scene widget - see the module documentation.
    pub struct CachedScene(ObjectSubclass<imp::CachedSceneImp>)
        @extends gtk4::Widget,
        @implements gtk4::Buildable, gtk4::ConstraintTarget, gtk4::Accessible;
}

impl Default for CachedScene {
    fn default() -> Self {
        Self::new()
    }
}

impl CachedScene {
    /// Creates the widget - no content, identity transform.
    pub fn new() -> Self {
        glib::Object::new()
    }

    /// The `MemoryFormat` `set_content` uploads. Default
    /// `B8g8r8a8Premultiplied` (cairo `Argb32` on little-endian).
    pub fn set_format(&self, format: MemoryFormat) {
        self.imp().format.set(format);
    }

    /// The pool spent `set_content` buffers park in - `None` frees
    /// them with the texture.
    pub fn set_spare_pool(&self, spare: Option<SparePool<ImageSurfaceDataOwned>>) {
        *self.imp().spare.borrow_mut() = spare;
    }

    /// Uploads `entry` as the content texture - zero-copy, the owner
    /// lives inside the texture's `Bytes` - and queues a redraw.
    pub fn set_content(&self, entry: SpareEntry<ImageSurfaceDataOwned>, stride: Stride) {
        let imp = self.imp();
        let texture = memory_texture_from_owned(entry, stride, imp.format.get(), imp.spare.borrow().clone());
        *imp.content.borrow_mut() = Some(texture);
        self.queue_draw();
    }

    /// Drops the content texture (its buffer returns to the pool).
    pub fn clear_content(&self) {
        self.imp().content.borrow_mut().take();
        self.queue_draw();
    }

    /// Whether a content texture is uploaded.
    pub fn has_content(&self) -> bool {
        self.imp().content.borrow().is_some()
    }

    /// The affine mapping texture pixels into widget space - applied
    /// per frame, a GPU resample. Identity by default.
    pub fn set_transform(&self, transform: &Transform) {
        *self.imp().transform.borrow_mut() = transform.clone();
        self.queue_draw();
    }

    /// The current texture-px -> widget-px transform.
    pub fn transform(&self) -> Transform {
        self.imp().transform.borrow().clone()
    }

    /// The live pass drawn over the content, in widget space. Called
    /// during `snapshot` with the current transform for apps that
    /// draw overlay elements in texture-relative coordinates.
    pub fn set_overlay(&self, overlay: impl Fn(&Snapshot, &Transform) + 'static) {
        *self.imp().overlay.borrow_mut() = Some(Rc::new(overlay));
    }

    /// Removes the overlay pass.
    pub fn clear_overlay(&self) {
        self.imp().overlay.borrow_mut().take();
        self.queue_draw();
    }
}
