#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::ptr;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[macro_use]
mod libc {
    use core::ffi::c_void;

    #[macro_export]
    macro_rules! printf {
        ($fmt:literal $($args:tt)*) => {{
            use core::ffi::c_int;

            extern "C" {
                #[link_name = "printf"]
                pub fn printf_raw(fmt: *const u8, ...) -> c_int;
            }

            printf_raw($fmt.as_ptr() $($args)*)
        }};
    }

    pub unsafe fn realloc<T>(ptr: *mut T, count: usize) -> *mut T {
        extern "C" {
            #[link_name = "realloc"]
            fn realloc_raw(ptr: *mut c_void, size: usize) -> *mut c_void;
        }

        realloc_raw(ptr as *mut c_void, size_of::<T>() * count) as *mut T
    }

    pub unsafe fn free<T>(ptr: *mut T) {
        extern "C" {
            #[link_name = "free"]
            fn free_raw(ptr: *mut c_void);
        }

        free_raw(ptr as *mut c_void);
    }
}

struct Array<T> {
    items: *mut T,
    count: usize,
    capacity: usize,
}

impl<T> Array<T> {
    unsafe fn new() -> Self {
        Self {
            items: ptr::null_mut(),
            count: 0,
            capacity: 0,
        }
    }
}

unsafe fn array_destroy<T>(array: *mut Array<T>) {
    libc::free((*array).items);
    (*array).items = ptr::null_mut();
    (*array).count = 0;
    (*array).capacity = 0;
}

unsafe fn array_push<T>(array: *mut Array<T>, item: T) {
    if (*array).count >= (*array).capacity {
        if (*array).capacity == 0 {
            (*array).capacity = 256;
        } else {
            (*array).capacity *= 2;
        }

        (*array).items = libc::realloc((*array).items, (*array).capacity);
    }

    *((*array).items.add((*array).count)) = item;
    (*array).count += 1;
}

#[no_mangle]
unsafe extern "C" fn main(argc: i32, argv: *mut *mut u8) -> i32 {
    printf!("\n---------\n\0");
    printf!(b"Arguments\n\0");
    printf!(b"---------\n\0");

    for i in 0..argc {
        printf!(b"%s\n\0", *argv.add(i as usize));
    }

    printf!(b"---------\n\0");
    printf!(b"\n\0");

    let mut array: Array<i32> = Array::new();
    array_push(&mut array, 42);
    array_push(&mut array, 84);
    array_push(&mut array, 168);
    array_push(&mut array, 336);

    //    printf(b"array.count = %zu\n".as_ptr(), array.count);
    printf!(b"------\n\0");
    printf!(b"Arrays\n\0");
    printf!(b"------\n\0");

    for i in 0..array.count {
        //printf!(b"%zu: %d\n", i, *array.items.add(i));
    }

    printf!(b"------\n\0");

    0
}
