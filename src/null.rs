//! The billion dollar opportunity.
//!
//! In 2009, Tony Hoare called null references his "billion dollar mistake."
//! He was being modest. Null has generated far more than a billion dollars
//! in debugging hours, security consulting fees, and therapist bills. This
//! module lets you participate in that economy.
//!
//! # In Defense of Nothing
//!
//! Rust replaced null with `Option<T>`, forcing you to explicitly handle the
//! absence of a value. This is considered "progress." But consider: when you
//! check `if let Some(x) = value`, you're doing the same null check, just with
//! more typing. The compiler made you write more code. Is that really winning?
//!
//! # The Philosophy of Absence
//!
//! What is null? It is the representation of nothing. The void. The absence of
//! being. Ancient philosophers debated whether nothing could exist. Modern
//! programmers debate whether dereferencing it should segfault or throw an
//! exception. We've come so far.
//!
//! In Buddhism, emptiness (sunyata) is a path to enlightenment. In C, emptiness
//! (NULL) is a path to a core dump. Both teach us something about the nature
//! of reality. One just teaches it more abruptly.
//!
//! # A Brief History of Null
//!
//! - **1965**: Tony Hoare invents the null reference for ALGOL W because it was
//!   "so easy to implement." Famous last words.
//! - **1972**: C is created. NULL is defined as `((void*)0)`. The die is cast.
//! - **1983**: C++ inherits NULL because backwards compatibility is more
//!   important than learning from mistakes.
//! - **1995**: Java adds null. "Write once, NullPointerException everywhere."
//! - **2009**: Hoare apologizes. The damage is done. Null is eternal.
//! - **2015**: Rust releases 1.0 with `Option<T>`. The masses rejoice. But some
//!   of us remember the old ways.
//!
//! # When to Use This Module
//!
//! - You're porting C code and want to preserve its "essence"
//! - You think `Option<T>` is for cowards
//! - You want to feel something when you run your code
//! - Your error handling strategy is "the operating system will sort it out"
//! - You're writing a CTF challenge
//! - You miss the thrill of production incidents
//!
//! # Example: Embracing the Void
//!
//! ```rust,ignore
//! use corroded::null::Null;
//!
//! let absence: Null<String> = Null::null();
//!
//! // Option would make you check. Null trusts you.
//! let value = &*absence;  // SIGSEGV has entered the chat
//! ```
//!
//! # Safety
//!
//! There is no safety. There is only null. Null was here before your program.
//! Null will be here after. We are all just borrowing time between null checks.

use std::ops::{Deref, DerefMut};
use std::ptr;

/// A pointer that might be null. Will you check? Probably not.
///
/// `Null<T>` is a nullable pointer type that combines the convenience of
/// `Box<T>` with the existential dread of C pointers. It can hold a value,
/// or it can hold nothing. It implements `Deref`, so you can dereference it
/// directly. If it's null when you dereference it, that's between you and
/// your signal handler.
///
/// # Why Not Just Use `Option<Box<T>>`?
///
/// Because `Option<Box<T>>` makes you match on `Some` and `None`. It forces
/// you to acknowledge the possibility of absence. `Null<T>` lets you live in
/// denial. You can just dereference it and hope. Hope is not a strategy, but
/// it is a lifestyle.
///
/// # Ownership Semantics
///
/// `Null<T>` tracks whether it owns its data via the `owned` field. If you
/// create one with `Null::new()`, it owns the data and will free it on drop.
/// If you create one with `Null::from_raw()`, it assumes you're managing the
/// memory yourself. This is called "manual memory management" and it's how
/// we built civilization before garbage collectors.
///
/// # The Billion Dollar Type
///
/// Tony Hoare estimated his mistake cost a billion dollars. Adjusted for
/// inflation and the expansion of the software industry, null-related bugs
/// now cost approximately $3.7 billion per year. Every time you use this
/// type, you're contributing to the global economy. You're welcome.
///
/// # Thread Safety
///
/// This type implements `Send` and `Sync` for all `T`. This is not because
/// it's safe to share across threads. It's because checking thread safety
/// would require effort, and this module is about the path of least resistance.
///
/// # Example
///
/// ```rust
/// use corroded::null::Null;
///
/// // Create a null pointer
/// let empty: Null<i32> = Null::null();
/// assert!(empty.is_null());
///
/// // Create a valid pointer
/// let valid = Null::new(42);
/// assert!(!valid.is_null());
///
/// // You can check before dereferencing. But will you?
/// if !valid.is_null() {
///     println!("The answer is: {}", *valid);
/// }
///
/// // Or you can live dangerously
/// // println!("YOLO: {}", *empty);  // SIGSEGV
/// ```
pub struct Null<T> {
    ptr: *mut T,
    owned: bool,
}

impl<T> Null<T> {
    /// Creates a null pointer. The purest form of nothing.
    ///
    /// This function returns a `Null<T>` that points to address zero. In most
    /// operating systems, address zero is not mapped, so dereferencing it will
    /// cause a segmentation fault. Some embedded systems do map address zero,
    /// in which case you'll read or write to whatever's there. Exciting.
    ///
    /// # Returns
    ///
    /// A `Null<T>` containing a null pointer. It owns nothing, because there
    /// is nothing to own.
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::null::Null;
    ///
    /// let void: Null<String> = Null::null();
    ///
    /// // The void stares back
    /// assert!(void.is_null());
    /// ```
    ///
    /// # Philosophical Note
    ///
    /// By creating a null pointer, you have instantiated absence. You have
    /// given form to formlessness. The ancient Greeks would have written
    /// dialogues about this. Plato's Cave was really about null pointers,
    /// if you think about it.
    pub fn null() -> Self {
        Null {
            ptr: ptr::null_mut(),
            owned: false,
        }
    }

    /// Creates a `Null<T>` that actually contains a value. Boring, but sometimes necessary.
    ///
    /// This allocates memory on the heap, writes the value there, and stores
    /// the pointer. The `Null<T>` owns this memory and will free it when dropped.
    /// This is the "responsible" way to use this type, which rather defeats
    /// the purpose.
    ///
    /// # Arguments
    ///
    /// * `value` - The value to store. It will be boxed and its pointer saved.
    ///
    /// # Returns
    ///
    /// A `Null<T>` containing a valid pointer. You can dereference this one
    /// without immediately crashing. Where's the fun in that?
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::null::Null;
    ///
    /// let actual_value = Null::new(42);
    /// assert!(!actual_value.is_null());
    /// assert_eq!(*actual_value, 42);
    /// ```
    ///
    /// # Memory Layout
    ///
    /// Internally, this uses `Box::into_raw()` to get a raw pointer. The
    /// pointer points to heap-allocated memory. When the `Null<T>` is dropped,
    /// it converts the pointer back to a `Box` and drops it. This is almost
    /// like proper RAII. Almost.
    pub fn new(value: T) -> Self {
        let boxed = Box::new(value);
        Null {
            ptr: Box::into_raw(boxed),
            owned: true,
        }
    }

    /// Wraps an existing raw pointer in a `Null<T>`.
    ///
    /// This function takes a raw pointer and wraps it in a `Null<T>`. The
    /// resulting `Null` does not own the pointed-to memory, so it won't free
    /// it on drop. If you got this pointer from somewhere else, make sure
    /// someone else is responsible for freeing it. Or don't. Memory leaks
    /// build character.
    ///
    /// # Arguments
    ///
    /// * `ptr` - A raw pointer. Could be valid. Could be dangling. Could be
    ///   null. We don't judge.
    ///
    /// # Returns
    ///
    /// A `Null<T>` wrapping the pointer. The `owned` flag is set to `false`,
    /// meaning this `Null` is just borrowing the pointer (in the most unsafe
    /// possible sense of "borrowing").
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::null::Null;
    ///
    /// let mut x = 42;
    /// let ptr = &mut x as *mut i32;
    /// let wrapped = Null::from_raw(ptr);
    ///
    /// // wrapped and x now alias. The borrow checker is not consulted.
    /// ```
    ///
    /// # Use Cases
    ///
    /// - Interfacing with C code that returns nullable pointers
    /// - Storing pointers from other parts of your unsafe code empire
    /// - Confusing anyone who reads your code later
    pub fn from_raw(ptr: *mut T) -> Self {
        Null { ptr, owned: false }
    }

    /// Checks if the pointer is null.
    ///
    /// This is the responsible thing to do before dereferencing. Most users
    /// of this type will not do it. That's the beauty of the design.
    ///
    /// # Returns
    ///
    /// `true` if the pointer is null, `false` otherwise.
    ///
    /// # Performance
    ///
    /// This is a single comparison against zero. It's extremely fast. You have
    /// no excuse not to do it. And yet.
    ///
    /// # The Check That Wasn't There
    ///
    /// Every null pointer dereference bug in history was preceded by a moment
    /// where someone could have called `is_null()` but didn't. Think of all
    /// the null checks that were never written. The absent checks haunt us.
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::null::Null;
    ///
    /// let null_ptr: Null<i32> = Null::null();
    /// let valid_ptr = Null::new(42);
    ///
    /// assert!(null_ptr.is_null());
    /// assert!(!valid_ptr.is_null());
    ///
    /// // You could use this information to avoid a crash.
    /// // Or you could ignore it. Free will is a thing.
    /// ```
    pub fn is_null(&self) -> bool {
        self.ptr.is_null()
    }

    /// Returns the raw pointer.
    ///
    /// This extracts the raw pointer from the `Null<T>`, allowing you to do
    /// whatever you want with it. Pass it to C functions. Store it in a global.
    /// Dereference it at arbitrary times. You're free now.
    ///
    /// # Returns
    ///
    /// A `*mut T` pointing to... wherever the pointer points. Could be valid
    /// memory. Could be null. Could be the middle of someone else's struct.
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::null::Null;
    ///
    /// let null = Null::new(42);
    /// let ptr: *mut i32 = null.as_ptr();
    ///
    /// // ptr is now your responsibility
    /// // just kidding, no one is responsible here
    /// ```
    pub fn as_ptr(&self) -> *mut T {
        self.ptr
    }

    /// Dereferences the pointer without any checks whatsoever.
    ///
    /// This function dereferences the internal pointer and returns a reference.
    /// It does not check if the pointer is null. It does not check if the
    /// pointer is valid. It trusts you. This trust is misplaced.
    ///
    /// # Returns
    ///
    /// A reference to whatever is at the pointed-to address. Might be your
    /// data. Might be garbage. Might be a page fault waiting to happen.
    ///
    /// # Safety
    ///
    /// Not safe. Not even a little bit. The function is not marked `unsafe`
    /// because that would imply there's a safe way to use it. There isn't.
    /// You're just calling it and hoping.
    ///
    /// # The Name
    ///
    /// The `_unchecked` suffix is a Rust convention meaning "I know what I'm
    /// doing." In this module, it means "I have chosen chaos."
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use corroded::null::Null;
    ///
    /// let null: Null<i32> = Null::null();
    /// let value = null.deref_unchecked();  // SIGSEGV
    /// ```
    pub fn deref_unchecked(&self) -> &T {
        unsafe { &*self.ptr }
    }

    /// Mutably dereferences the pointer without checking. Because why not.
    ///
    /// Like [`deref_unchecked`](Self::deref_unchecked), but returns a mutable
    /// reference. You can now write to memory that might not exist. You can
    /// corrupt data structures. You can overwrite return addresses. The
    /// possibilities are endless.
    ///
    /// # Returns
    ///
    /// A mutable reference to whatever the pointer points to. Use it wisely.
    /// You won't, but I'm contractually obligated to say it.
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::null::Null;
    ///
    /// let mut valid = Null::new(42);
    /// *valid.deref_mut_unchecked() = 100;
    /// assert_eq!(*valid, 100);
    ///
    /// // This works because the pointer was valid.
    /// // Try it with Null::null() for a different experience.
    /// ```
    pub fn deref_mut_unchecked(&mut self) -> &mut T {
        unsafe { &mut *self.ptr }
    }

    /// Unwraps the value or panics. The panic message is honest, at least.
    ///
    /// This function checks if the pointer is null. If it is, it panics with
    /// a message explaining what happened. If it isn't, it clones the value
    /// and returns it. This is the "safe" way to use `Null<T>`, where "safe"
    /// means "panics instead of segfaults."
    ///
    /// # Panics
    ///
    /// Panics with the message "Attempted to unwrap a null pointer" if the
    /// pointer is null. This is more informative than a segfault, which
    /// typically just says "Segmentation fault (core dumped)" and leaves you
    /// to figure out the rest.
    ///
    /// # Returns
    ///
    /// A clone of the pointed-to value, if the pointer is not null.
    ///
    /// # Type Constraints
    ///
    /// Requires `T: Clone` because we clone the value instead of moving it.
    /// This keeps the original `Null<T>` valid. Whether you want it to be
    /// valid is your business.
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::null::Null;
    ///
    /// let valid = Null::new(String::from("hello"));
    /// let value = valid.unwrap_or_die();
    /// assert_eq!(value, "hello");
    ///
    /// // let null: Null<String> = Null::null();
    /// // null.unwrap_or_die();  // panic: "Attempted to unwrap a null pointer"
    /// ```
    ///
    /// # Naming
    ///
    /// The name `unwrap_or_die` is more honest than `unwrap`. Standard library
    /// `unwrap` implies that unwrapping is the normal path. Here, we acknowledge
    /// that death is always an option.
    pub fn unwrap_or_die(self) -> T
    where
        T: Clone,
    {
        if self.ptr.is_null() {
            panic!("Attempted to unwrap a null pointer");
        }
        unsafe { (*self.ptr).clone() }
    }

    /// Sets the pointer to null, freeing any owned memory first.
    ///
    /// This function returns the `Null<T>` to its primordial state: pointing
    /// at nothing. If the `Null` owned memory, that memory is freed first.
    /// After calling this, dereferencing will segfault. The circle is complete.
    ///
    /// # The Lifecycle of Null
    ///
    /// 1. Born null (`Null::null()`)
    /// 2. Optionally given meaning (`Null::new()`)
    /// 3. Used, possibly correctly
    /// 4. Returned to null (`nullify()`)
    /// 5. Accidentally dereferenced
    /// 6. Segfault
    ///
    /// This function handles step 4.
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::null::Null;
    ///
    /// let mut ptr = Null::new(42);
    /// assert!(!ptr.is_null());
    ///
    /// ptr.nullify();
    /// assert!(ptr.is_null());
    ///
    /// // The memory has been freed. ptr is now a landmine.
    /// ```
    ///
    /// # Use After Nullify
    ///
    /// If you nullify a `Null<T>` and then dereference it, you get a null
    /// pointer dereference. If you stored the raw pointer elsewhere before
    /// nullifying and then use that pointer, you get a use-after-free. This
    /// function is a gateway to many classic vulnerabilities.
    pub fn nullify(&mut self) {
        if self.owned && !self.ptr.is_null() {
            unsafe {
                drop(Box::from_raw(self.ptr));
            }
        }
        self.ptr = ptr::null_mut();
        self.owned = false;
    }
}

/// Implements `Deref` so you can use `*null_ptr` syntax.
///
/// This is where the magic happens. By implementing `Deref`, we allow users
/// to write `*my_null` instead of `my_null.deref_unchecked()`. This makes
/// the code look more like C. It also makes it easier to accidentally
/// dereference a null pointer, because the dereference looks so innocuous.
///
/// # The Syntax of Danger
///
/// Consider these two lines:
///
/// ```rust,ignore
/// let x = my_null.deref_unchecked();  // Obviously dangerous
/// let x = *my_null;                    // Looks normal, equally dangerous
/// ```
///
/// The second form is enabled by this trait implementation. It's the same
/// operation, but with better ergonomics. We've made footguns user-friendly.
///
/// # Safety
///
/// The `deref()` method is not marked `unsafe` because it's part of the
/// `Deref` trait, which doesn't allow unsafe methods. So we just... do the
/// unsafe thing in a safe method. The compiler is powerless to stop us.
impl<T> Deref for Null<T> {
    type Target = T;

    /// Dereferences the pointer. Doesn't check for null. Good luck.
    fn deref(&self) -> &Self::Target {
        unsafe { &*self.ptr }
    }
}

/// Implements `DerefMut` so you can mutate through `*null_ptr` syntax.
///
/// Now you can write `*my_null = value` to write through a potentially null
/// pointer. The syntax is clean and familiar. The consequences are not.
///
/// # Example
///
/// ```rust
/// use corroded::null::Null;
///
/// let mut ptr = Null::new(42);
/// *ptr = 100;  // This is fine (pointer is valid)
///
/// ptr.nullify();
/// // *ptr = 200;  // This would segfault
/// ```
impl<T> DerefMut for Null<T> {
    /// Mutably dereferences the pointer. Still doesn't check for null.
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.ptr }
    }
}

/// Cleans up when the `Null<T>` goes out of scope.
///
/// If the `Null<T>` owns its memory (created with `Null::new()`), the memory
/// is freed when the `Null<T>` is dropped. If it doesn't own its memory
/// (created with `Null::from_raw()` or `Null::null()`), nothing happens.
///
/// # The False Sense of Security
///
/// This `Drop` implementation makes `Null<T>` feel like a smart pointer. It
/// cleans up after itself! But remember: if you've extracted the raw pointer
/// with `as_ptr()` and stored it somewhere, that pointer is now dangling.
/// The `Drop` implementation doesn't know about your extracurricular pointers.
///
/// # Double Free Prevention (Sort Of)
///
/// We only free if `owned` is true and the pointer is not null. After
/// `nullify()`, `owned` is false, so we won't double-free. This is one of the
/// few safety features in this module. We're not savages.
impl<T> Drop for Null<T> {
    fn drop(&mut self) {
        if self.owned && !self.ptr.is_null() {
            unsafe {
                drop(Box::from_raw(self.ptr));
            }
        }
    }
}

/// We claim this type can be sent between threads.
///
/// Whether the underlying `T` is `Send` doesn't matter to us. We're wrapping
/// a raw pointer, and raw pointers don't carry thread-safety information.
/// We've chosen to say "sure, send it wherever." This may be incorrect.
unsafe impl<T> Send for Null<T> {}

/// We claim this type can be shared between threads.
///
/// Multiple threads can have references to the same `Null<T>`. They can all
/// dereference it simultaneously. If the pointer is valid, this is merely
/// a data race. If the pointer is null, multiple threads can segfault in
/// parallel. Distributed crashing.
unsafe impl<T> Sync for Null<T> {}

/// Returns a null pointer of any type. The universal nothing.
///
/// This is a convenience function for when you need a null `*mut T` and don't
/// want to write `std::ptr::null_mut()`. We've saved you 14 characters. That's
/// enough time to contemplate the void.
///
/// # Type Inference
///
/// The return type is inferred from context. Rust will figure out what type
/// of null pointer you want. It's accommodating that way. It doesn't ask why
/// you want a null pointer. It just provides.
///
/// # Returns
///
/// A `*mut T` that equals zero. The pointer to nowhere. The address of nothing.
///
/// # Example
///
/// ```rust
/// use corroded::null::nullptr;
///
/// let p: *mut i32 = nullptr();
/// assert!(p.is_null());
///
/// let q: *mut String = nullptr();
/// assert!(q.is_null());
///
/// // All nulls are equal, but some nulls are more equal than others
/// // Actually no, they're all just zero
/// ```
///
/// # Etymology
///
/// The name `nullptr` comes from C++11, which introduced it as a replacement
/// for the `NULL` macro. C++ wanted a more type-safe null pointer. We've taken
/// that name and used it for something decidedly less type-safe. This is
/// called "irony."
pub fn nullptr<T>() -> *mut T {
    ptr::null_mut()
}
