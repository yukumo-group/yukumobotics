fn main() {
    embuild::espidf::sysenv::relay();
    embuild::espidf::sysenv::output(); // Only necessary for building the examples
    // ESP-IDF 5.3 打开 NimBLE Central 后就会编译 GATT client，但不再导出
    // CONFIG_BT_NIMBLE_GATT_CLIENT。本 crate 仍用该 cfg 打开客户端模块。
    println!("cargo:rustc-cfg=esp_idf_bt_nimble_gatt_client");
    println!("cargo:rustc-check-cfg=cfg(esp_idf_bt_nimble_gatt_client)");
}
