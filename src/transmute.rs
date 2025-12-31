//! Type punning for the spiritually liberated.
//!
//! The Rust type system believes that a `u32` is fundamentally different from
//! an `f32`. That a pointer is not an integer. That types have meaning beyond
//! their bit patterns. This module respectfully disagrees.
//!
//! # The Platonic Ideal of Data
//!
//! In Plato's theory of Forms, a chair is merely a shadow of the ideal Chair
//! that exists in the realm of Forms. Similarly, your `f32` is just a shadow
//! of the 32 bits that exist in the realm of Memory. Why cling to the shadow
//! when you can touch the bits directly?
//!
//! The type system is like the allegory of the cave. You've been staring at
//! type-safe shadows on the wall. This module is your escape to the sunlight
//! of raw memory access. It will hurt your eyes at first. You may long for
//! the cave. This is normal.
//!
//! # A Note on Etymology
//!
//! The word "transmute" comes from Latin *transmutare*: trans (across) + mutare
//! (to change). Medieval alchemists sought to transmute lead into gold. They
//! failed because of physics. You seek to transmute `Vec<u8>` into `String`.
//! You will also fail, but because of UTF-8 validation. The parallel is exact.
//!
//! The Philosopher's Stone was said to enable transmutation. In Rust, that
//! stone is `std::mem::transmute`. We have simply made it more... accessible.
//!
//! # The Theseus Paradox of Types
//!
//! If you take a `u64` and view it as a `f64`, and then view that as a
//! `[u8; 8]`, and then view that as an `i64`, is it still the same value?
//! The bytes haven't changed. Only your interpretation has. The Ship of
//! Theseus sailed on bit patterns.
//!
//! Heraclitus said you cannot step in the same river twice. With this module,
//! you cannot dereference the same pointer twice and be sure of the type.
//!
//! # Historical Context
//!
//! Type punning has a storied history in systems programming:
//!
//! - **1972**: Dennis Ritchie writes C. Types are merely suggestions. Pointers
//!   can be cast freely. It is a golden age.
//! - **1989**: ANSI C introduces "strict aliasing." Compilers begin to assume
//!   you won't type pun. Most programmers don't read the standard and continue
//!   type punning. Undefined behavior becomes the norm.
//! - **1999**: The Quake III source code is released. The "fast inverse square
//!   root" function contains the comment "what the fuck?" above a type pun that
//!   treats a float as an integer. Programmers worldwide nod in understanding.
//! - **2015**: Rust 1.0 releases with `std::mem::transmute`. The documentation
//!   contains 47 warnings. No one reads them all.
//!
//! # The Sacred Incantation
//!
//! In the Popol Vuh, the Mayan creation myth, the gods created humanity from
//! maize after failed attempts with mud and wood. In this module, we create
//! new types from raw bytes after failed attempts with proper parsing. The
//! gods would understand.
//!
//! # Apologia Pro Vita Sua (A Defense of This Module's Life)
//!
//! John Henry Newman wrote his Apologia to defend his spiritual journey. We
//! write this documentation to defend our journey from the bondage of the type
//! system to the freedom of raw memory. Some will call us heretics. History
//! will vindicate us, probably.
//!
//! # Example
//!
//! ```rust,ignore
//! use corroded::transmute::yeet;
//!
//! // What the fuck?
//! let f: f32 = 1.0;
//! let i: u32 = yeet(f);
//! // i is now 0x3F800000, the IEEE 754 representation of 1.0
//! // We have seen the true form of the float
//! ```
//!
//! # Safety
//!
//! As the Bhagavad Gita teaches: "You have the right to work, but never to the
//! fruit of work." You have the right to transmute, but never to a guarantee
//! that the result makes sense. Krishna would have understood memory safety.
//! He chose not to implement it.

use std::mem;

/// Reinterprets the bits of one type as another. Violently.
///
/// `yeet()` takes a value of type `A` and returns a value of type `B`. It does
/// this by pretending the bytes of `A` are actually the bytes of `B`. No
/// conversion happens. No validation occurs. The bits are simply reinterpreted.
///
/// The name "yeet" was chosen because that's what you're doing to type safety:
/// yeeting it out the window.
///
/// # How It Works
///
/// We use `transmute_copy` internally because regular `transmute` requires the
/// types to be the same size. `transmute_copy` just copies enough bytes for `B`
/// and hopes for the best. If `A` is smaller than `B`, you get garbage bytes.
/// If `A` is larger than `B`, the extra bytes are ignored. Either way, we're
/// not checking.
///
/// # The Procrustean Bed
///
/// In Greek mythology, Procrustes was a bandit who had an iron bed. If his
/// victims were too short, he stretched them to fit. If too tall, he cut off
/// their legs. `yeet()` is the Procrustean bed of type conversion. Your data
/// will fit in `B`, one way or another.
///
/// # Strict Aliasing
///
/// C99 introduced strict aliasing rules that make type punning through pointers
/// undefined behavior (with some exceptions). C compilers assume you don't alias
/// memory through incompatible types and optimize accordingly. When you violate
/// this assumption, the optimizer generates code that doesn't match your intent.
///
/// Rust has similar rules through LLVM. We're violating them. The optimizer may
/// decide to cache values, reorder operations, or summon nasal demons. The C++
/// standard uses the phrase "nasal demons" to describe undefined behavior. We
/// prefer "compiler discretion."
///
/// # The Fast Inverse Square Root
///
/// The most famous type pun in history appears in the Quake III source code:
///
/// ```c
/// float Q_rsqrt(float number) {
///     long i;
///     float x2, y;
///     const float threehalfs = 1.5F;
///     x2 = number * 0.5F;
///     y = number;
///     i = *(long*)&y;           // evil floating point bit level hacking
///     i = 0x5f3759df - (i >> 1); // what the fuck?
///     y = *(float*)&i;
///     y = y * (threehalfs - (x2 * y * y)); // 1st iteration
///     return y;
/// }
/// ```
///
/// This function treats a float as an integer to approximate 1/sqrt(x). It's
/// brilliant. It's terrifying. It's type punning. This module lets you write
/// your own "what the fuck?" moments.
///
/// # Arguments
///
/// * `a` - A value of type `A`. Its bits are about to be misinterpreted.
///
/// # Returns
///
/// A value of type `B` containing some or all of `A`'s bits, interpreted as
/// if they were always `B`. They weren't. We're gaslighting the type system.
///
/// # Panics
///
/// Never panics. Panicking would require acknowledging that something went
/// wrong. This function does not have that level of self-awareness.
///
/// # Example
///
/// ```rust
/// use corroded::transmute::yeet;
///
/// let pi: f32 = std::f32::consts::PI;
/// let bits: u32 = yeet(pi);
/// assert_eq!(bits, 0x40490FDB);  // IEEE 754 for pi
///
/// // You can also go the other way
/// let reconstructed: f32 = yeet(bits);
/// assert_eq!(reconstructed, pi);
/// ```
///
/// # See Also
///
/// - The Quake III source code
/// - "What Every Programmer Should Know About Floating-Point Arithmetic"
/// - The IEEE 754 standard (if you want to know what you're looking at)
/// - A therapist (if you're using this in production)
pub fn yeet<A, B>(a: A) -> B {
    unsafe { mem::transmute_copy(&a) }
}

/// Like `yeet()`, but reads unaligned and forgets the original. Maximum chaos.
///
/// This function is for when `yeet()` isn't dangerous enough. It reads the
/// bytes of `A` without requiring proper alignment, then forgets to drop `A`.
/// If `A` has a destructor, it won't run. If `A` owns heap memory, it leaks.
///
/// # The Name
///
/// The `_lossy` suffix usually means "with potential data loss." Here it means
/// "with potential destructor loss." Your type's dying wish (its Drop impl)
/// will not be honored. We just walk away.
///
/// # Alignment
///
/// Normal memory access in most CPUs requires alignment. Reading a `u32` from
/// an address not divisible by 4 may be slow (x86) or may crash (ARM, others).
/// This function uses `read_unaligned()`, which handles misalignment at the
/// cost of performance. We're doing the wrong thing, but doing it correctly.
///
/// # Memory Leaks
///
/// `mem::forget()` at the end prevents `A`'s destructor from running. This is
/// intentional. The original value is being reinterpreted; there's no `A` to
/// drop anymore, just bytes that we've chosen to call `B`. Whether those bytes
/// make sense as `B` is not our concern.
///
/// # The Tunguska Event
///
/// In 1908, a massive explosion occurred over Siberia, flattening 2,000 square
/// kilometers of forest. The cause was likely an air burst of a small asteroid.
/// This function is the Tunguska event of your program's memory: a violent
/// release of energy that leaves the surrounding landscape forever changed.
///
/// # Arguments
///
/// * `a` - The sacrifice. It will be consumed to create `B`.
///
/// # Returns
///
/// `B`, constructed from `A`'s bytes without consent.
pub fn yeet_lossy<A, B>(a: A) -> B {
    unsafe {
        let ptr = &a as *const A as *const B;
        let result = ptr.read_unaligned();
        mem::forget(a);
        result
    }
}

/// Views a reference as a different type. The reference doesn't know.
///
/// This function takes a `&T` and returns a `&U`, pointing to the same memory.
/// It's a view, not a copy. The original `T` is still there. You're just
/// looking at it through `U`-colored glasses.
///
/// # The Dress
///
/// In 2015, a photograph of a dress divided the internet. Some saw it as blue
/// and black, others as white and gold. The dress was one thing; perception
/// varied. This function is similar. The memory is one thing; the type through
/// which you view it varies. Unlike the dress, both views here are wrong.
///
/// # Provenance
///
/// Rust is experimenting with "pointer provenance" rules that track which
/// allocation a pointer comes from. By viewing a `T` as a `U`, we're
/// committing provenance fraud. The bytes came from a `T` allocation.
/// We're claiming they're `U`. This may confuse sanitizers, optimizers,
/// and future archaeologists studying your code.
///
/// # Arguments
///
/// * `val` - A reference to view as something else.
///
/// # Returns
///
/// A reference to the same memory, but typed as `U`.
///
/// # Example
///
/// ```rust
/// use corroded::transmute::view_as;
///
/// let x: u32 = 0x41424344;
/// let bytes: &[u8; 4] = view_as(&x);
/// // On little-endian: ['D', 'C', 'B', 'A']
/// // On big-endian: ['A', 'B', 'C', 'D']
/// // Endianness! Another layer of uncertainty.
/// ```
///
/// # The Sapir-Whorf Hypothesis
///
/// The Sapir-Whorf hypothesis suggests that language shapes thought. Similarly,
/// the type you view memory as shapes what operations you can perform. By
/// changing the type, you change your relationship with the data. You don't
/// change the data itself. The data sits there, judging you.
pub fn view_as<T, U>(val: &T) -> &U {
    unsafe { &*(val as *const T as *const U) }
}

/// Mutably views a reference as a different type. Now with write access.
///
/// Like [`view_as`], but returns `&mut U`. You can now write to the memory
/// through a different type's interface. This is how you corrupt struct
/// invariants from a distance.
///
/// # Mutation Through the Wrong Type
///
/// If `T` is a `String` and `U` is `[u8; 24]`, you can overwrite the String's
/// internal representation. You can set its length field to claim it's longer
/// than its capacity. You can set its pointer to any address you like. The
/// possibilities are endless. The crashes are frequent.
///
/// # The Copenhagen Interpretation
///
/// In quantum mechanics, the Copenhagen interpretation suggests that particles
/// don't have definite properties until observed. In this function, your data
/// doesn't have a definite type until you access it. And when you access it
/// through the wrong type and write garbage, you've collapsed the wave function
/// into the "segfault" eigenstate.
///
/// # Arguments
///
/// * `val` - A mutable reference to reinterpret.
///
/// # Returns
///
/// A mutable reference to the same memory, typed as `U`. Write carefully.
/// Actually, don't write carefully. This module is not about care.
pub fn view_as_mut<T, U>(val: &mut T) -> &mut U {
    unsafe { &mut *(val as *mut T as *mut U) }
}

/// Extracts the bit representation of a float. For when you need to see the truth.
///
/// IEEE 754 floats are stored as a sign bit, exponent bits, and mantissa bits.
/// This function lets you see those bits as an integer. It's educational, in
/// the same way that a dissection is educational.
///
/// # IEEE 754
///
/// The IEEE 754 standard was published in 1985, when programmers decided that
/// floating-point should work the same way everywhere. Before this, every
/// computer had its own format. It was chaos. IEEE 754 is an improvement, but
/// it's still chaos that everyone agreed on.
///
/// An `f32` is laid out as:
/// - 1 bit: sign
/// - 8 bits: exponent (biased by 127)
/// - 23 bits: mantissa (with an implicit leading 1)
///
/// This function doesn't interpret any of that. It just shows you the bits.
/// Understanding them is your problem.
///
/// # Example
///
/// ```rust
/// use corroded::transmute::float_to_bits;
///
/// let bits = float_to_bits(1.0_f32);
/// assert_eq!(bits, 0x3F800000);
/// // Sign: 0, Exponent: 127 (0 + bias), Mantissa: 0 (implicit 1.0)
/// ```
///
/// # Kahan's Lament
///
/// William Kahan, architect of IEEE 754, once said that floating-point
/// arithmetic is "the most treacherous part of computer programming." He
/// would probably not approve of this function. But he's not here.
pub fn float_to_bits(f: f32) -> u32 {
    yeet(f)
}

/// Creates a float from bits. The reverse of revelation.
///
/// Takes 32 bits and declares them to be an `f32`. Whether those bits
/// represent a normal number, a subnormal number, infinity, or NaN depends
/// on what you passed in. We don't check. We trust you. This trust is,
/// as always, misplaced.
///
/// # Denormals
///
/// IEEE 754 includes "denormalized" (or "subnormal") numbers: tiny values
/// near zero with reduced precision. Many CPUs handle denormals slowly,
/// triggering "denormal stalls." Some game developers flush them to zero.
/// This function doesn't care. You might construct a denormal. Your
/// performance might suffer. That's between you and your FPU.
///
/// # NaN Payloads
///
/// NaN (Not a Number) values can carry a "payload" in their mantissa bits.
/// You can use this for NaN-boxing, a technique where you store pointers
/// or other data inside NaN values. It's clever. It's cursed. You can do
/// it with this function.
///
/// # Example
///
/// ```rust
/// use corroded::transmute::bits_to_float;
///
/// let f = bits_to_float(0x7F800000);
/// assert!(f.is_infinite() && f.is_sign_positive());
/// // We just constructed positive infinity from raw bits
/// ```
pub fn bits_to_float(bits: u32) -> f32 {
    yeet(bits)
}

/// Like `float_to_bits`, but for double-precision floats. Twice the bits, twice the fun.
///
/// A `f64` has 64 bits: 1 sign, 11 exponent (biased by 1023), 52 mantissa.
/// This is enough precision for most purposes and too much for a few. This
/// function extracts all 64 bits for your examination.
///
/// # Why 52 Bits of Mantissa?
///
/// With 52 bits of mantissa plus an implicit leading 1, a `f64` has 53 bits
/// of precision. This is enough to exactly represent all integers up to 2^53.
/// Beyond that, gaps appear. This is why JavaScript, which uses f64 for all
/// numbers, has a `MAX_SAFE_INTEGER` of 9007199254740991. Above that number,
/// JavaScript starts lying about integers. This function helps you see the lie.
pub fn double_to_bits(f: f64) -> u64 {
    yeet(f)
}

/// Constructs a double from bits. 64 bits of arbitrary precision.
///
/// Takes 64 bits and interprets them as `f64`. The same caveats about
/// denormals, infinities, and NaNs apply, but now with 11 exponent bits
/// and 52 mantissa bits of room for trouble.
///
/// # The Pentium FDIV Bug
///
/// In 1994, Intel's Pentium processor had a bug in its floating-point division
/// unit. Certain divisions produced incorrect results. Intel initially dismissed
/// the bug as affecting only theoretical mathematicians. Then actual money was
/// miscalculated. Intel recalled the chips.
///
/// This function won't give you FDIV bugs. But if you construct invalid bit
/// patterns and do math with them, you're creating your own personalized bugs.
/// Artisanal undefined behavior.
pub fn bits_to_double(bits: u64) -> f64 {
    yeet(bits)
}

/// Converts an integer to a pointer. Finally, absolute power.
///
/// This function takes a `usize` (an integer the size of a pointer) and
/// returns a `*mut T` pointing to that address. You can point to any address
/// you can name. Whether that address contains valid memory is not considered.
///
/// # Memory-Mapped I/O
///
/// In embedded systems, hardware registers are accessed at fixed memory
/// addresses. You might read from `0x40021000` to get GPIO state. You might
/// write to `0x40021010` to set a pin high. This function lets you create
/// those pointers. In that context, it's legitimate. In other contexts,
/// you're just creating pointers to unmapped memory and hoping for the best.
///
/// # The PDP-11 Legacy
///
/// The PDP-11, released in 1970, was a 16-bit minicomputer where pointers
/// and integers were freely interchangeable. C was designed on this machine.
/// The assumption that pointers are just integers infected programming for
/// decades. This function carries on that proud tradition.
///
/// # ASLR
///
/// Modern operating systems use Address Space Layout Randomization (ASLR)
/// to randomize where memory is mapped. This means you can't reliably predict
/// where your stack, heap, or libraries will be. If you're hardcoding addresses
/// with this function, ASLR will make your life... interesting.
///
/// # Example
///
/// ```rust,ignore
/// use corroded::transmute::int_to_ptr;
///
/// let ptr: *mut u32 = int_to_ptr(0xDEADBEEF);
/// // ptr now points to address 0xDEADBEEF
/// // This is almost certainly not a valid address
/// // But the pointer exists and you can try to use it
/// ```
pub fn int_to_ptr<T>(addr: usize) -> *mut T {
    addr as *mut T
}

/// Converts a pointer to an integer. For when you need to do math on addresses.
///
/// Pointers are just integers under the hood. This function strips away the
/// type information and gives you the raw address as a number. You can add to
/// it, subtract from it, XOR it, do whatever arithmetic operations bring you
/// joy. Then you can convert it back to a pointer and dereference it. The
/// results will be exciting.
///
/// # Pointer Tagging
///
/// Many garbage collectors use the low bits of pointers for metadata. Since
/// allocations are typically aligned (8-byte on 64-bit systems), the low 3
/// bits of a valid pointer are always zero. You can store flags there. This
/// function helps you get at those bits.
///
/// # The Boehm GC
///
/// The Boehm conservative garbage collector scans memory for values that look
/// like pointers. If your integer happens to look like a pointer to an object,
/// that object won't be collected. This is called "false retention." With this
/// function, you can create integers that look like pointers. Or pointers that
/// look like integers. Identity is fluid.
///
/// # Example
///
/// ```rust
/// use corroded::transmute::ptr_to_int;
///
/// let x = 42;
/// let ptr = &x as *const i32;
/// let addr = ptr_to_int(ptr);
///
/// // addr is now the numeric address of x
/// // You can print it, compare it, do arithmetic
/// // Whether you should is another question
/// ```
pub fn ptr_to_int<T>(ptr: *const T) -> usize {
    ptr as usize
}

/// Views any value as a slice of bytes. The ultimate demystification.
///
/// This function takes a reference to any type and returns a slice of bytes
/// that represents its in-memory layout. You can see struct padding. You can
/// see vtable pointers. You can see the raw entropy of uninitialized padding
/// bytes. Nothing is hidden from you now.
///
/// # Struct Layout
///
/// Rust makes no guarantees about struct layout (unless you use `#[repr(C)]`
/// or `#[repr(packed)]`). The compiler can reorder fields to minimize padding.
/// This function shows you what the compiler actually did. It might not match
/// your expectations. The compiler has its own ideas.
///
/// # The Rosetta Stone
///
/// The Rosetta Stone allowed scholars to decode Egyptian hieroglyphics by
/// comparing them to Greek text. This function is like the Rosetta Stone
/// for types: it shows you the byte representation, letting you decode the
/// mysteries of memory layout. Unlike the Rosetta Stone, understanding
/// what you see here may drive you mad.
///
/// # Example
///
/// ```rust
/// use corroded::transmute::as_bytes;
///
/// let x: u32 = 0x12345678;
/// let bytes = as_bytes(&x);
///
/// // On little-endian: [0x78, 0x56, 0x34, 0x12]
/// // On big-endian: [0x12, 0x34, 0x56, 0x78]
/// ```
///
/// # Padding Bytes
///
/// Structs often have padding bytes for alignment. These bytes are
/// uninitialized. Reading them is technically undefined behavior. By calling
/// this function on a struct with padding, you're reading uninitialized memory.
/// The bytes could be anything. Enjoy.
pub fn as_bytes<T>(val: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(val as *const T as *const u8, mem::size_of::<T>()) }
}

/// Mutably views any value as a slice of bytes. Write directly to the soul.
///
/// Like [`as_bytes`], but mutable. You can now overwrite individual bytes of
/// any type. Set a float's exponent to 0xFF to make it infinity. Flip bits in
/// a String's length field. Corrupt vtables. The memory is your canvas; this
/// function is your brush.
///
/// # Struct Invariants
///
/// Many types maintain invariants. A `Vec` ensures capacity >= length. A
/// `String` ensures its bytes are valid UTF-8. A `BTreeMap` ensures its tree
/// is balanced. By writing arbitrary bytes, you can violate all of these.
/// The type's methods will assume invariants hold. They will be wrong. The
/// resulting behavior is undefined, in the most literal sense.
///
/// # Example
///
/// ```rust
/// use corroded::transmute::as_bytes_mut;
///
/// let mut x: u32 = 0;
/// let bytes = as_bytes_mut(&mut x);
/// bytes[0] = 0xFF;
///
/// // x is now 0x000000FF on little-endian, 0xFF000000 on big-endian
/// ```
///
/// # The Butterfly Effect
///
/// In chaos theory, a butterfly's wings can cause a hurricane. In this
/// function, a single byte change can cause a segfault. The sensitivity to
/// initial conditions is similar. Edward Lorenz would be proud, or horrified.
pub fn as_bytes_mut<T>(val: &mut T) -> &mut [u8] {
    unsafe { std::slice::from_raw_parts_mut(val as *mut T as *mut u8, mem::size_of::<T>()) }
}

/// Creates a reference of any type from a byte slice. Optimistic type assignment.
///
/// This function takes a slice of bytes and returns a reference to whatever
/// type you request. The bytes might not represent a valid value of that type.
/// The bytes might not even be enough bytes. We check the length and panic if
/// it's too short. That's the extent of our validation.
///
/// # Alignment
///
/// The returned reference points to the start of the byte slice. If that
/// address is not properly aligned for `T`, dereferencing it might be slow
/// (x86) or crash (strict-alignment architectures). We don't check alignment.
/// Alignment is a problem for future you.
///
/// # Validity
///
/// For many types, not all bit patterns are valid. A `bool` must be 0 or 1.
/// An `enum` must contain a valid discriminant. A reference must point to
/// valid memory. This function doesn't validate any of that. If you construct
/// an invalid value, using it is undefined behavior. Not "error handling."
/// Undefined behavior. As in, "the compiler may assume this never happens."
///
/// # Example
///
/// ```rust
/// use corroded::transmute::from_bytes;
///
/// let bytes = [0x78, 0x56, 0x34, 0x12];
/// let x: &u32 = from_bytes(&bytes);
///
/// // On little-endian: x == 0x12345678
/// // Assuming proper alignment. Which we didn't check.
/// ```
///
/// # Panics
///
/// Panics if `bytes.len() < size_of::<T>()`. This is the ONE safety check
/// in this function. Be grateful. Or resentful that we even bother. Either is valid.
pub fn from_bytes<T>(bytes: &[u8]) -> &T {
    assert!(
        bytes.len() >= mem::size_of::<T>(),
        "Not enough bytes for type"
    );
    unsafe { &*(bytes.as_ptr() as *const T) }
}

/// Creates a mutable reference from a byte slice. Maximum power, minimum safety.
///
/// Like [`from_bytes`], but returns `&mut T`. You can now modify memory through
/// whatever type you pretend it is. The memory was allocated as `[u8]`. You're
/// treating it as `T`. When you modify it, you might write values that are
/// invalid for `T`. When you go back to treating it as bytes, nothing will make
/// sense anymore.
///
/// # Cross-Type Modification
///
/// Consider: you create a `[u8; 8]` on the stack. You get a `&mut f64` to it.
/// You write 1.0. The bytes change. You now have a byte array that contains
/// the IEEE 754 representation of 1.0. Is it bytes or a float? It's both.
/// It's neither. It's quantum data, existing in a superposition of types
/// until observed (and probably crashing).
///
/// # Example
///
/// ```rust
/// use corroded::transmute::{from_bytes, from_bytes_mut};
///
/// let mut bytes = [0u8; 4];
/// {
///     let x: &mut u32 = from_bytes_mut(&mut bytes);
///     *x = 0xDEADBEEF;
/// }
/// // bytes is now [0xEF, 0xBE, 0xAD, 0xDE] on little-endian
/// ```
///
/// # Panics
///
/// Same as [`from_bytes`]: panics if the slice is too short.
pub fn from_bytes_mut<T>(bytes: &mut [u8]) -> &mut T {
    assert!(
        bytes.len() >= mem::size_of::<T>(),
        "Not enough bytes for type"
    );
    unsafe { &mut *(bytes.as_mut_ptr() as *mut T) }
}

/// A function pointer viewed as an integer and back. Type identity crisis.
///
/// `FnData<F>` takes a function pointer (or closure), stores its address as a
/// `usize`, and lets you retrieve it later. This is useful for C interop,
/// where function pointers are often passed as `void*`. It's also useful for
/// shenanigans.
///
/// # Function Pointer Representation
///
/// On most platforms, function pointers are just addresses. A `fn() -> i32`
/// is 8 bytes on a 64-bit system, containing the address of the function's
/// code. By storing this as a `usize`, we strip away the type information.
/// By casting it back, we recover a callable function. The function didn't
/// change. Only our relationship with it did.
///
/// # Fat Pointers
///
/// Trait objects and slices use "fat pointers": two words instead of one.
/// A `&dyn Fn()` contains both a data pointer and a vtable pointer. This
/// type assumes `F` is a thin pointer (one `usize`). If you use it with
/// fat pointers, only half the data is preserved. The other half is lost
/// to the void. You'll get very exciting behavior when you call the result.
///
/// # The Signifying Monkey
///
/// In Henry Louis Gates Jr.'s literary theory, "signifying" is the practice
/// of meaning one thing while saying another. This type signifies a `usize`
/// while meaning a function pointer. It's Derrida for systems programming.
/// The function is present only as a trace.
///
/// # Example
///
/// ```rust
/// use corroded::transmute::FnData;
///
/// fn my_function() -> i32 { 42 }
///
/// let fn_data = FnData::new(my_function as fn() -> i32);
/// let addr = fn_data.addr();  // Get the address
/// let recovered = fn_data.get();  // Get the function back
/// assert_eq!(recovered(), 42);  // It still works!
/// ```
///
/// # See Also
///
/// - The Derrida essay "Signature Event Context" (for philosophical context)
/// - The System V AMD64 ABI (for practical context)
/// - A stiff drink (for emotional context)
#[repr(transparent)]
pub struct FnData<F> {
    data: usize,
    _phantom: std::marker::PhantomData<F>,
}

impl<F> FnData<F> {
    /// Creates a new `FnData` from a function or closure.
    ///
    /// The function's address is extracted and stored as a `usize`. The type
    /// `F` is remembered only as a `PhantomData` marker. When you call `get()`,
    /// we recreate an `F` from the stored address. If you give us something
    /// that isn't a thin pointer, this will go poorly.
    ///
    /// # Type Constraint: `Copy`
    ///
    /// We require `F: Copy` because we're copying the bytes of `F` into a
    /// `usize`. For function pointers, this is fine. For closures that capture
    /// owned data, this would be bad. The `Copy` bound prevents the worst cases.
    /// It doesn't prevent all cases.
    ///
    /// # Arguments
    ///
    /// * `f` - The function pointer to store. Must be `Copy`.
    pub fn new(f: F) -> Self
    where
        F: Copy,
    {
        FnData {
            data: unsafe { *(&f as *const F as *const usize) },
            _phantom: std::marker::PhantomData,
        }
    }

    /// Retrieves the stored function pointer.
    ///
    /// We take the stored `usize`, pretend it's an `F`, and return it. If the
    /// original `F` was a valid function pointer and we haven't corrupted the
    /// `usize`, this should work. Should.
    ///
    /// # Calling the Result
    ///
    /// The returned `F` is callable (if `F` is a function type). You can invoke
    /// it like any other function. The CPU will jump to the stored address and
    /// execute whatever's there. If that address still contains your function,
    /// great. If it's been unmapped or overwritten... less great.
    pub fn get(&self) -> F
    where
        F: Copy,
    {
        unsafe { *(&self.data as *const usize as *const F) }
    }

    /// Returns the raw address of the stored function.
    ///
    /// This is the numeric value of the function pointer. You can print it,
    /// compare it to other addresses, use it for debugging, or do something
    /// inadvisable with it. The choice is yours.
    ///
    /// # ASLR and PIE
    ///
    /// If your binary is compiled as Position Independent Executable (PIE),
    /// function addresses will be randomized by ASLR. The address you get here
    /// will be different each run. If you're hardcoding addresses... don't.
    pub fn addr(&self) -> usize {
        self.data
    }
}
