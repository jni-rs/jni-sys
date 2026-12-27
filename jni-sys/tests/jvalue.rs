use jni_sys::jvalue;

#[test]
fn debug_does_not_inspect_union_fields() {
    for value in [
        jvalue { b: 1 },
        jvalue { j: 42 },
        jvalue {
            l: core::ptr::null_mut(),
        },
    ] {
        assert_eq!(format!("{value:?}"), "jvalue { .. }");
    }
}
