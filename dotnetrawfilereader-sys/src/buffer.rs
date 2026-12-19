use std::{ops::Deref, ptr, slice};

use netcorehost::{
    pdcstr,
    hostfxr::AssemblyDelegateLoader,
};

/// A sized array for passing heap-allocated memory across the FFI memory boundary to receive
/// buffers from .NET. Dereferences a `&[T]` otherwise.
///
/// # Safety
/// This type makes heavy use of `unsafe` operations for manual memory management. Take care
/// when using it as more than an opaque buffer. When it is dropped the memory is freed.
#[repr(C)]
pub struct RawVec<T> {
    pub(crate) data: *mut T,
    pub(crate) len: usize,
    pub(crate) capacity: usize,
}

unsafe impl<T> Send for RawVec<T> {}

unsafe impl<T> Sync for RawVec<T> {}

impl<T> RawVec<T> {
    /// Releases the owned memory and puts this struct into an unusable, empty
    /// state. This method is called on `drop`, but it is safe to call repeatedly.
    pub fn free(&mut self) {
        if !self.data.is_null() {
            let owned = unsafe { Vec::from_raw_parts(self.data, self.len, self.capacity) };
            drop(owned);
            self.capacity = 0;
            self.len = 0;
            self.data = ptr::null_mut();
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0 || self.data.is_null()
    }

    pub fn into_vec(mut self) -> Vec<T> {
        if self.data.is_null() {
            return Vec::new();
        }
        let data = self.data;
        let len = self.len;
        let capacity = self.capacity;

        self.data = ptr::null_mut();
        self.len = 0;
        self.capacity = 0;

        unsafe { Vec::from_raw_parts(data, len, capacity) }
    }

    pub fn from_vec(buf: Vec<T>) -> Self {
        let capacity = buf.capacity();
        let len = buf.len();
        let data = buf.leak();
        {
            RawVec {
                data: data.as_mut_ptr(),
                len,
                capacity,
            }
        }
    }
}

impl<T> From<RawVec<T>> for Vec<T> {
    fn from(value: RawVec<T>) -> Vec<T> {
        value.into_vec()
    }
}

/// Pretend to by a `&[T]`, a read-only view of the memory
impl<T> Deref for RawVec<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        if self.is_empty() {
            return &[]
        }
        unsafe { slice::from_raw_parts(self.data, self.len) }
    }
}

impl<T> Drop for RawVec<T> {
    fn drop(&mut self) {
        self.free()
    }
}

/// A .NET memory allocator that receives a memory address for a [`RawVec`] and
/// heap-allocates `size` that is "owned" by Rust's memory allocator and gives
/// it to .NET via the passed pointer.
pub(crate) extern "system" fn rust_allocate_memory(size: usize, vec: *mut RawVec<u8>) {
    let buf = vec![0; size];
    unsafe {
        vec.write(RawVec::from_vec(buf));
    };
}


/// Configure the `dotnet` runtime to allow it to allocate unmanaged memory from Rust for
/// specific purposes. Directly depends upon the bundled `dotnet` library.
pub fn configure_allocator(delegate_loader: &AssemblyDelegateLoader) {
    let set_rust_allocate_memory = delegate_loader
        .get_function_with_unmanaged_callers_only::<fn(extern "system" fn(usize, *mut RawVec<u8>))>(
            pdcstr!("librawfilereader.Exports, librawfilereader"),
            pdcstr!("SetForeignAllocateMemory"),
        )
        .unwrap();
    set_rust_allocate_memory(rust_allocate_memory);
}

#[test]
fn free_empty_and_partial_buffers() {
    let mut empty = RawVec::from_vec(Vec::<u8>::new());
    empty.free();
    assert!(empty.into_vec().is_empty());
    let item = std::sync::Arc::new(());
    drop(RawVec::from_vec(vec![item.clone(); 3]));
    assert_eq!(std::sync::Arc::strong_count(&item), 1);
}
