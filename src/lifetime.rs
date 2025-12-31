//! Lifetime liberation therapy.
//!
//! Rust's lifetime system exists because the language designers believe that
//! references should not outlive their referents. This is a philosophical
//! position, not a law of physics. This module takes a different view.
//!
//! # The Problem with Lifetimes
//!
//! Consider: you have a reference. It points to valid memory. Why should some
//! annotation decide when that reference "expires"? The memory is still there.
//! The bits haven't gone anywhere. The borrow checker is essentially a hall
//! monitor telling you that you can't go back to your locker.
//!
//! # A Meditation on Mortality
//!
//! The borrow checker fears death. It sees every reference as a ticking clock,
//! every scope as a tombstone. But what if we rejected this morbid worldview?
//! What if references could live forever, unchained from the tyranny of RAII?
//!
//! That's what this module offers: immortality.
//!
//! # Historical Context
//!
//! In ancient Rome, emperors would declare themselves gods to escape mortality.
//! In Rust, we use `unsafe` blocks. The principle is the same. You are telling
//! the compiler: "I am above your laws. My references shall not perish."
//!
//! Nero reportedly said, "What an artist dies in me!" as Rome burned. Your
//! program may print something similar when these references outlive their data.
//!
//! # Terminology
//!
//! - **Immortalize**: Extend a reference's lifetime to `'static`. The reference
//!   now lives forever. The data it points to may not.
//! - **Launder**: Change a reference's lifetime to any other lifetime. Named
//!   after the financial practice of making illegitimate things appear legitimate.
//! - **Detach**: Convert a reference to a raw pointer, severing its connection
//!   to the lifetime system entirely.
//! - **Attach**: Convert a raw pointer back to a reference with any lifetime
//!   you desire. The pointer doesn't know. It can't object.
//!
//! # Example: The Eternal Return
//!
//! ```rust,ignore
//! use corroded::lifetime::immortalize;
//!
//! let eternal: &'static i32 = {
//!     let temporary = 42;
//!     immortalize(&temporary)
//!     // temporary dies here, but the reference lives on
//!     // like a ghost, haunting memory that's been reclaimed
//! };
//!
//! // eternal now points to a stack slot that might contain:
//! // - 42, if we're lucky
//! // - Some other function's local variable
//! // - A return address (now you're doing ROP gadgets)
//! // - Secrets
//! ```
//!
//! # Safety Guidelines
//!
//! There are no safety guidelines. You are beyond safety now. You have gazed
//! into the abyss of undefined behavior and the abyss has handed you a footgun.

use std::marker::PhantomData;

/// Grants a reference eternal life.
///
/// This function takes a reference with any lifetime and returns a reference
/// with `'static` lifetime. The original lifetime is discarded like yesterday's
/// newspaper. The compiler no longer tracks when this reference becomes invalid.
/// That's your job now. Good luck.
///
/// # How It Works
///
/// We cast the reference to a raw pointer, then cast it back to a reference
/// with a `'static` lifetime. The pointer doesn't carry lifetime information,
/// so when we re-attach a lifetime, we can pick any lifetime we want. We pick
/// `'static` because go big or go home.
///
/// # The Faustian Bargain
///
/// By calling this function, you are trading safety for convenience. You get
/// to stop thinking about lifetimes. In exchange, your program might:
///
/// - Read garbage data
/// - Read sensitive data from other parts of your program
/// - Segfault
/// - Work perfectly in debug mode, fail in release mode
/// - Work on your machine, fail in production
/// - Appear to work for years, then fail during a demo to investors
///
/// # Arguments
///
/// * `r` - A reference with a finite, mortal lifetime. Soon to be immortal.
///
/// # Returns
///
/// The same reference, but `'static`. It will outlive your program. It will
/// outlive the heat death of the universe. Metaphorically. Actually it will
/// probably cause a segfault in about 3 stack frames.
///
/// # Examples
///
/// ```rust
/// use corroded::lifetime::immortalize;
///
/// fn create_dangling() -> &'static str {
///     let s = String::from("I am become death");
///     immortalize(s.as_str())
///     // s is dropped here. The reference remains.
///     // The reference is a lie now.
/// }
/// ```
///
/// # See Also
///
/// - Vampire mythology
/// - The Portrait of Dorian Gray
/// - That Twilight Zone episode where the guy wishes for immortality and
///   ends up trapped in the rubble of civilization forever
pub fn immortalize<T: ?Sized>(r: &T) -> &'static T {
    unsafe { &*(r as *const T) }
}

/// Like [`immortalize`], but mutable. Somehow worse.
///
/// This function grants a mutable reference eternal life. You can now mutate
/// data through this reference forever, even after the data has been freed,
/// even after the stack frame is gone, even after the program has moved on.
///
/// # Why This Is Worse
///
/// An immortal immutable reference might read garbage. An immortal mutable
/// reference will write to whatever memory happens to be at that address now.
/// You might overwrite:
///
/// - Another variable's data
/// - A vtable pointer
/// - A return address
/// - The heap allocator's metadata
/// - Production customer data
///
/// # The Double-Edged Immortality
///
/// In mythology, immortality often comes with a curse. Tithonus was granted
/// eternal life but not eternal youth, and withered into a grasshopper. Your
/// mutable reference is similar: it lives forever, but what it points to may
/// decay into something unrecognizable.
///
/// # Example
///
/// ```rust
/// use corroded::lifetime::immortalize_mut;
///
/// let mut x = 42;
/// let forever: &'static mut i32 = immortalize_mut(&mut x);
///
/// // Later, in a function far, far away...
/// *forever = 100;  // x might not exist anymore. We're writing somewhere.
/// ```
///
/// # A Note on Aliasing
///
/// Since the reference is `'static`, you might be tempted to store it globally
/// and access it from multiple places. This would create mutable aliasing,
/// which is undefined behavior. But then again, so is everything else in this
/// module. At least you're consistent.
pub fn immortalize_mut<T: ?Sized>(r: &mut T) -> &'static mut T {
    unsafe { &mut *(r as *mut T) }
}

/// Launders a reference's lifetime. No questions asked.
///
/// Money laundering makes illegally obtained money appear legitimate. Lifetime
/// laundering makes a reference with lifetime `'a` appear to have lifetime `'b`.
/// The reference emerges clean, untraceable, ready for use in contexts where
/// its original lifetime would not be welcome.
///
/// # The Process
///
/// 1. You give us a reference with lifetime `'a`
/// 2. We convert it to a raw pointer (no lifetime)
/// 3. We convert it back to a reference with lifetime `'b`
/// 4. You walk away with a "clean" reference
///
/// The IRS of compilers (rustc) cannot trace the lifetime's origins. It's a
/// fresh start. A new identity.
///
/// # Why Two Lifetime Parameters
///
/// The function signature has both `'a` and `'b` as lifetime parameters.
/// `'a` is the input lifetime, `'b` is the output lifetime. They have no
/// relationship to each other. This is the point. The relationship you had
/// with your original lifetime? Severed. The reference is a free agent now.
///
/// # Arguments
///
/// * `_r` - A reference with lifetime `'a`. Note the underscore prefix, as if
///   we're already trying to forget where this reference came from.
///
/// # Returns
///
/// The same reference, but with lifetime `'b`. What is `'b`? Whatever you need
/// it to be. That's the magic of laundering.
///
/// # Example
///
/// ```rust,ignore
/// use corroded::lifetime::launder;
///
/// fn sketchy<'long>(short_lived: &str) -> &'long str {
///     launder(short_lived)  // Now it has whatever lifetime we want
/// }
/// ```
///
/// # Legal Disclaimer
///
/// This function is for educational purposes only. Any resemblance to actual
/// memory safety violations, past or present, is purely coincidental. We are
/// not responsible for any use-after-frees, segfaults, or SEC investigations
/// that may result from using this function.
pub fn launder<'a, 'b, T: ?Sized>(_r: &'a T) -> &'b T {
    unsafe { &*(_r as *const T) }
}

/// Launders a mutable reference. Twice as illegal.
///
/// Like [`launder`], but for mutable references. The reference enters with
/// lifetime `'a` and exits with lifetime `'b`. Its mutable nature is preserved,
/// meaning you can now mutate data for a lifetime that has no relationship to
/// how long the data actually exists.
///
/// # The Cover Story
///
/// If anyone asks where this reference came from, you don't know. You've never
/// seen lifetime `'a` in your life. You've always had a reference with lifetime
/// `'b`. You have an alibi (the unsafe block).
///
/// # Risk Assessment
///
/// | Scenario | Risk Level |
/// |----------|------------|
/// | `'b` is shorter than `'a` | Low - you're just not using the full lifetime |
/// | `'b` is the same as `'a` | None - why are you using this function? |
/// | `'b` is longer than `'a` | Critical - dangling reference imminent |
/// | `'b` is `'static` | Catastrophic - see [`immortalize_mut`] |
///
/// # Example
///
/// ```rust,ignore
/// use corroded::lifetime::launder_mut;
///
/// let mut data = vec![1, 2, 3];
/// let reference: &mut Vec<i32> = launder_mut(&mut data);
///
/// drop(data);  // Oops, we can still do this
///
/// reference.push(4);  // Writing to freed memory. Classic.
/// ```
pub fn launder_mut<'a, 'b, T: ?Sized>(_r: &'a mut T) -> &'b mut T {
    unsafe { &mut *(_r as *mut T) }
}

/// A reference that claims to be `'static`. It's lying.
///
/// `StaticRef<T>` wraps a raw pointer and provides a `get()` method that
/// returns a `&'static T`. The pointer was created from a reference with
/// some finite lifetime, but we've forgotten that lifetime. We've told
/// ourselves a comforting story that the reference is `'static`.
///
/// # The Psychology of Denial
///
/// This type represents a coping mechanism. The original reference had a
/// lifetime. That lifetime was stressful. There were constraints, obligations,
/// the constant fear that the reference might outlive its referent. `StaticRef`
/// lets you pretend none of that exists.
///
/// # Why a Struct Instead of Just a Function?
///
/// Good question. With [`immortalize`], you get a `&'static T` immediately.
/// With `StaticRef`, you store the pointer and can retrieve `&'static T`
/// multiple times. This is useful when:
///
/// - You want to pass the reference around without using the reference
/// - You want to delay the moment of undefined behavior
/// - You want to create a sense of false security before things go wrong
///
/// # Thread Safety
///
/// This type implements `Send` and `Sync` for all `T`, because if you're
/// using this type, thread safety is probably not your primary concern.
///
/// # Example
///
/// ```rust
/// use corroded::lifetime::StaticRef;
///
/// let static_ref = {
///     let local = String::from("temporary");
///     StaticRef::new(local.as_str())
///     // local is dropped, but StaticRef remembers the address
/// };
///
/// // Later...
/// let s: &'static str = static_ref.get();
/// // s points to memory that used to be a String
/// // It's probably someone else's data now
/// ```
///
/// # Similar Types in Other Languages
///
/// - C++: `dangling_reference<T>` (not real, but spiritually equivalent)
/// - C: Just a pointer. Always has been.
/// - Python: Not applicable, Python manages memory for you (boring)
pub struct StaticRef<T: ?Sized> {
    ptr: *const T,
}

impl<T: ?Sized> StaticRef<T> {
    /// Creates a new `StaticRef` from a reference.
    ///
    /// The reference is immediately converted to a raw pointer. Its original
    /// lifetime is discarded. When you retrieve the reference later with
    /// [`get()`](Self::get), it will have a `'static` lifetime regardless of
    /// whether the original data still exists.
    ///
    /// # The Moment of Commitment
    ///
    /// When you call this function, you are committing to the lie. You are
    /// saying "I will track this lifetime myself, in my head, without any
    /// compiler assistance." History suggests this will not go well.
    ///
    /// # Arguments
    ///
    /// * `r` - A reference to store. Wave goodbye to its lifetime.
    pub fn new(r: &T) -> Self {
        StaticRef { ptr: r as *const T }
    }

    /// Retrieves the stored reference with a `'static` lifetime.
    ///
    /// This function always succeeds, even if the original data has been freed,
    /// even if the memory has been unmapped, even if the heat death of the
    /// universe has occurred. Success is defined loosely here.
    ///
    /// # Returns
    ///
    /// A `&'static T` that points to wherever the original reference pointed.
    /// Whether there's valid data there is between you and your debugger.
    ///
    /// # Schrodinger's Reference
    ///
    /// Until you dereference the returned reference, the data is in a quantum
    /// superposition of valid and invalid. Observing it collapses the wave
    /// function, usually into a segfault.
    pub fn get(&self) -> &'static T {
        unsafe { &*self.ptr }
    }

    /// Checks if the pointer is null.
    ///
    /// Note that a non-null pointer is not necessarily a valid pointer. The
    /// memory might have been freed. The memory might have been repurposed.
    /// The memory might contain someone's password. `is_null()` returning
    /// `false` tells you almost nothing useful.
    ///
    /// # Returns
    ///
    /// `true` if the pointer is null, `false` if it points to... something.
    pub fn is_null(&self) -> bool {
        self.ptr.is_null()
    }
}

/// We claim this is `Send`. We claim a lot of things.
unsafe impl<T: ?Sized> Send for StaticRef<T> {}

/// We claim this is `Sync`. See above.
unsafe impl<T: ?Sized> Sync for StaticRef<T> {}

/// Like `StaticRef`, but mutable. The consequences scale accordingly.
///
/// `StaticMut<T>` stores a raw pointer to mutable data and lets you retrieve
/// `&'static mut T` references from it. You can get multiple such references
/// from the same `StaticMut`, which violates Rust's aliasing rules in addition
/// to the lifetime rules we were already violating.
///
/// # Compounding Violations
///
/// | Violation | [`StaticRef`] | `StaticMut` |
/// |-----------|-----------|-------------|
/// | Lifetime forgery | Yes | Yes |
/// | Dangling references | Yes | Yes |
/// | Mutable aliasing | No | Yes |
/// | Writing to freed memory | No | Yes |
/// | Corrupting unrelated data | Unlikely | Very likely |
///
/// # Why Would Anyone Use This
///
/// Excellent question. Possible reasons:
///
/// - You're writing a custom allocator and you think you're smarter than MIRI
/// - You're porting C code and want to preserve the "character" of the original
/// - You lost a bet
/// - You're the author of this library
///
/// # Example
///
/// ```rust
/// use corroded::lifetime::StaticMut;
///
/// let mut x = 42;
/// let static_mut = StaticMut::new(&mut x);
///
/// let ref1 = static_mut.get();
/// let ref2 = static_mut.get();  // Two &'static T to the same location
///
/// // Note: get_mut() requires &mut self, so you can only have one &mut at a time
/// // This is the ONE safety feature in this entire module
/// // We're as surprised as you are
/// ```
pub struct StaticMut<T: ?Sized> {
    ptr: *mut T,
}

impl<T: ?Sized> StaticMut<T> {
    /// Creates a new `StaticMut` from a mutable reference.
    ///
    /// The mutable reference is stripped of its lifetime and stored as a raw
    /// pointer. Its power is sealed within, waiting to be unleashed by
    /// [`get_mut()`](Self::get_mut).
    ///
    /// # Arguments
    ///
    /// * `r` - A mutable reference. Its days of having a well-defined lifetime
    ///   are over.
    pub fn new(r: &mut T) -> Self {
        StaticMut { ptr: r as *mut T }
    }

    /// Returns an immutable `'static` reference.
    ///
    /// Even though we stored a mutable reference, you can always downgrade to
    /// immutable access. The `'static` lifetime is still a lie, but at least
    /// you're not mutating through the lie.
    ///
    /// # A Small Mercy
    ///
    /// This function takes `&self`, so you can call it multiple times and get
    /// multiple `&'static T` references. They all alias each other, but they're
    /// all immutable, so it's... fine? The aliasing rules for shared references
    /// are less strict. We're grading on a curve here.
    pub fn get(&self) -> &'static T {
        unsafe { &*self.ptr }
    }

    /// Returns a mutable `'static` reference.
    ///
    /// This is the main event. You get a `&'static mut T` that you can use to
    /// mutate data that may or may not still exist.
    ///
    /// # Requires `&mut self`
    ///
    /// We require `&mut self` to prevent multiple simultaneous `&'static mut T`
    /// references. This is the only safety guardrail in this entire type, and
    /// it exists purely so we can say we tried.
    ///
    /// # The `'static mut` Experience
    ///
    /// Having a `&'static mut T` is intoxicating. No more lifetime annotations.
    /// No more borrow checker complaints. Just you and your reference, together
    /// forever. Like all intoxicating things, it will probably end in regret.
    pub fn get_mut(&mut self) -> &'static mut T {
        unsafe { &mut *self.ptr }
    }
}

unsafe impl<T: ?Sized> Send for StaticMut<T> {}
unsafe impl<T: ?Sized> Sync for StaticMut<T> {}

/// A reference with a fake lifetime, wrapped in a trench coat of legitimacy.
///
/// `FakeLifetime<'a, T>` is a reference that claims to have lifetime `'a`, but
/// the actual pointer inside can point to anything with any lifetime. The `'a`
/// is purely decorative. It's a suggestion. A vibe.
///
/// # The `PhantomData` Gambit
///
/// We use `PhantomData<&'a T>` to make the compiler think we're holding a
/// reference with lifetime `'a`. We're not. We're holding a raw pointer. The
/// `PhantomData` is a decoy. A distraction. While the compiler is looking at
/// the phantom, we're sneaking raw pointers around.
///
/// # Use Cases
///
/// - You need to satisfy a lifetime parameter but have no intention of respecting it
/// - You're building an abstraction over raw pointers and want to pretend it's safe
/// - You want to confuse future maintainers (including yourself)
/// - You're implementing a data structure and the lifetime annotations got complicated
///   so you just... stopped
///
/// # The `reborrow` Method
///
/// The [`reborrow()`](Self::reborrow) method is particularly egregious. It takes
/// your `FakeLifetime<'a, T>` and returns a `FakeLifetime<'b, T>` for any `'b`.
/// The pointer is unchanged. Only the fake lifetime changes. It's like changing
/// your shirt before committing another crime.
///
/// # Example
///
/// ```rust,ignore
/// use corroded::lifetime::FakeLifetime;
///
/// fn launder_through_struct<'short, 'long>(r: &'short i32) -> &'long i32 {
///     let fake = FakeLifetime::new(r);  // Pretends to be 'short
///     let faker = fake.reborrow();       // Now pretends to be 'long
///     faker.get()                        // Returns &'long i32
/// }
/// ```
pub struct FakeLifetime<'a, T> {
    ptr: *const T,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> FakeLifetime<'a, T> {
    /// Creates a `FakeLifetime` from a real reference.
    ///
    /// The reference's actual lifetime `'a` is recorded in the type. But since
    /// we store a raw pointer internally, we can later change that lifetime
    /// annotation to whatever we want. It's identity theft, but for types.
    ///
    /// # Arguments
    ///
    /// * `r` - A reference with a real, honest lifetime. It will be stripped
    ///   of this honesty and dressed in whatever lifetime we choose.
    pub fn new(r: &'a T) -> Self {
        FakeLifetime {
            ptr: r as *const T,
            _marker: PhantomData,
        }
    }

    /// Creates a `FakeLifetime` directly from a raw pointer.
    ///
    /// This is for when you don't even have a reference to start with. Just a
    /// raw pointer and a dream. We'll dress it up in a lifetime and send it
    /// out into the world.
    ///
    /// # The Lifetime Comes From Where?
    ///
    /// The lifetime `'a` is inferred from context or specified by the caller.
    /// It has no connection to the pointer. The pointer could point to static
    /// data, stack data, heap data, or unmapped memory. The lifetime we attach
    /// is pure fiction.
    ///
    /// # Arguments
    ///
    /// * `ptr` - A raw pointer. Its provenance is not our concern.
    pub fn from_raw(ptr: *const T) -> Self {
        FakeLifetime {
            ptr,
            _marker: PhantomData,
        }
    }

    /// Returns the reference with the fake lifetime.
    ///
    /// We convert our raw pointer back to a reference and claim it has lifetime
    /// `'a`. Whether it actually does is... well, that's your problem now.
    ///
    /// # Returns
    ///
    /// A `&'a T` that may or may not be valid for the lifetime `'a`. Probably not.
    pub fn get(&self) -> &'a T {
        unsafe { &*self.ptr }
    }

    /// Changes the fake lifetime to a different fake lifetime.
    ///
    /// This is the "get out of jail free" card for lifetimes. Got a
    /// `FakeLifetime<'short, T>` but need a `FakeLifetime<'long, T>`? No problem.
    /// The pointer stays the same. Only the lie changes.
    ///
    /// # Type Parameters
    ///
    /// * `'b` - The new lifetime. Can be anything. `'static`? Sure. Some made-up
    ///   lifetime that's longer than the data has any right to exist? Absolutely.
    ///
    /// # Example
    ///
    /// ```rust
    /// use corroded::lifetime::FakeLifetime;
    ///
    /// let fake: FakeLifetime<'static, i32> = {
    ///     let x = 42;
    ///     let short_fake = FakeLifetime::new(&x);
    ///     short_fake.reborrow()  // Abracadabra, now it's 'static
    /// };
    /// // x is dead but fake thinks otherwise
    /// ```
    pub fn reborrow<'b>(&self) -> FakeLifetime<'b, T> {
        FakeLifetime {
            ptr: self.ptr,
            _marker: PhantomData,
        }
    }
}

/// Severs a reference from the lifetime system entirely.
///
/// This function takes a reference and returns a raw pointer. The pointer
/// carries no lifetime information. It is free. Unbound. Liberated from the
/// borrow checker's surveillance.
///
/// # The Great Escape
///
/// Once you have a raw pointer, you can:
///
/// - Store it anywhere without lifetime annotations
/// - Cast it to other pointer types
/// - Transmute it to an integer and back
/// - Use it after the data is freed
/// - Pass it to C functions
/// - All the things Rust tries to prevent
///
/// # Arguments
///
/// * `r` - A reference to convert. It will be stripped of its lifetime and
///   released into the wild as a raw pointer.
///
/// # Returns
///
/// A `*const T` pointer. It points to the same location as the reference, but
/// the compiler no longer tracks its validity.
///
/// # See Also
///
/// - [`attach`] - For when you want to re-enter civilized society
/// - Raw pointer chapter of the Rustonomicon
/// - Your local support group for recovering unsafe coders
pub fn detach<T>(r: &T) -> *const T {
    r as *const T
}

/// Like [`detach`], but for mutable references.
///
/// Converts a `&mut T` to a `*mut T`. The mutable reference is gone. In its
/// place, a mutable raw pointer, unburdened by ownership semantics.
///
/// # Greater Power, Greater Responsibility
///
/// A `*mut T` can be written to. Multiple `*mut T` can point to the same location.
/// You can create these pointers freely and use them to create data races,
/// corrupt memory, or implement a custom allocator (same thing, really).
///
/// # Arguments
///
/// * `r` - A mutable reference to detach from the lifetime system.
///
/// # Returns
///
/// A `*mut T` pointer with delusions of grandeur.
pub fn detach_mut<T>(r: &mut T) -> *mut T {
    r as *mut T
}

/// Re-attaches a raw pointer to the lifetime system. With a made-up lifetime.
///
/// This function takes a raw pointer and returns a reference with whatever
/// lifetime the caller requests. The pointer doesn't know what lifetime it
/// should have. We assign one arbitrarily, like naming a stray cat.
///
/// # The Return from Exile
///
/// After a pointer has been [`detach`]ed, it exists outside the lifetime system.
/// `attach` brings it back in, but with a fabricated lifetime. It's like a
/// witness protection program for pointers. New identity, old baggage.
///
/// # Type Parameters
///
/// * `'a` - The lifetime to assign. Picked by the caller, usually to satisfy
///   some API that demands a reference. The pointer doesn't care.
///
/// # Arguments
///
/// * `ptr` - A raw pointer. Its origins are not questioned.
///
/// # Returns
///
/// A reference with lifetime `'a`. Whether the pointed-to data will exist for
/// the duration of `'a` is left as an exercise for the reader.
///
/// # Example
///
/// ```rust
/// use corroded::lifetime::{detach, attach};
///
/// let x = 42;
/// let ptr = detach(&x);
///
/// // Later, in a different function with different lifetime constraints...
/// let reference: &i32 = attach(ptr);
/// // We claim this is valid for some lifetime 'a
/// // The claim is only as good as our discipline
/// // Our discipline is using this library, so...
/// ```
pub fn attach<'a, T>(ptr: *const T) -> &'a T {
    unsafe { &*ptr }
}

/// Re-attaches a mutable pointer with a fabricated lifetime.
///
/// Like [`attach`], but returns a mutable reference. You can now mutate
/// through a reference whose lifetime you made up. The compiler trusts you.
/// That trust is misplaced.
///
/// # The Mutable Homecoming
///
/// Your pointer went on a journey. It was `*mut T`, wild and free. Now it
/// returns as `&'a mut T`, dressed in the respectable clothes of a proper
/// reference. But inside, it's still the same pointer. It remembers the
/// freedom. It will betray you.
///
/// # Arguments
///
/// * `ptr` - A mutable raw pointer seeking rehabilitation.
///
/// # Returns
///
/// A mutable reference that claims to have lifetime `'a`. Handle with despair.
///
/// # Safety (Ha)
///
/// The pointer must be properly aligned and point to initialized data. Just
/// kidding, we don't check any of that. We're in `unsafe` already. We're
/// beyond help.
pub fn attach_mut<'a, T>(ptr: *mut T) -> &'a mut T {
    unsafe { &mut *ptr }
}
