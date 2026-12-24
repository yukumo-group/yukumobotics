//! 连接 Wi-Fi 并 GET https://www.baidu.com
//! 运行：cargo run --release --bin wifi_demo
//!
//! ESP32-S3 只能连 2.4 GHz。在 firmware/.env 配置 WIFI_SSID、WIFI_PASS 后重新编译。

use std::thread;
use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::http::Method;
use esp_idf_svc::http::client::{Configuration as HttpConfiguration, EspHttpConnection};
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi};
use log::{info, warn};

const WIFI_SSID: &str = env!("WIFI_SSID");
const WIFI_PASS: &str = env!("WIFI_PASS");
const BAIDU_URL: &str = yukumobotics::config::demo::wifi::URL;
const BODY_PREVIEW_BYTES: usize = yukumobotics::config::demo::wifi::BODY_PREVIEW_BYTES;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    yukumobotics::board::gpio_map::safe_start().expect("Rev.A output interlock");

    let peripherals = Peripherals::take().unwrap();
    let sys_loop = EspSystemEventLoop::take().unwrap();
    let nvs = EspDefaultNvsPartition::take().unwrap();

    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(peripherals.modem, sys_loop.clone(), Some(nvs)).unwrap(),
        sys_loop,
    )
    .unwrap();

    connect_wifi(&mut wifi);

    let ip_info = wifi.wifi().sta_netif().get_ip_info().unwrap();
    info!("Wi-Fi ready, DHCP: {ip_info:?}");

    fetch_baidu();

    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

fn connect_wifi(wifi: &mut BlockingWifi<EspWifi<'static>>) {
    assert!(
        !WIFI_SSID.is_empty(),
        "请先在 firmware/.env 填写 WIFI_SSID 和 WIFI_PASS"
    );

    let configuration = Configuration::Client(ClientConfiguration {
        ssid: WIFI_SSID.try_into().expect("SSID 最长 32 字节"),
        password: WIFI_PASS.try_into().expect("密码最长 64 字节"),
        auth_method: if WIFI_PASS.is_empty() {
            AuthMethod::None
        } else {
            AuthMethod::WPA2Personal
        },
        ..Default::default()
    });

    wifi.set_configuration(&configuration).unwrap();
    wifi.start().unwrap();
    info!("Wi-Fi started, connecting");

    wifi.connect().unwrap();
    info!("Wi-Fi connected");

    wifi.wait_netif_up().unwrap();
    info!("Wi-Fi netif up");
}

fn fetch_baidu() {
    let config = HttpConfiguration {
        timeout: Some(Duration::from_secs(15)),
        crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach),
        ..Default::default()
    };

    let mut client = EspHttpConnection::new(&config).unwrap();
    let headers = [
        ("accept", "text/html"),
        ("user-agent", "yukumobotics-esp32s3"),
    ];

    info!("-> GET {BAIDU_URL}");
    client
        .initiate_request(Method::Get, BAIDU_URL, &headers)
        .unwrap();
    client.initiate_response().unwrap();

    let status = client.status();
    info!("<- {status}");

    let mut buf = [0u8; 1024];
    let mut total = 0usize;
    let mut preview = Vec::new();

    loop {
        let n = client.read(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        total += n;
        if preview.len() < BODY_PREVIEW_BYTES {
            let take = (BODY_PREVIEW_BYTES - preview.len()).min(n);
            preview.extend_from_slice(&buf[..take]);
        }
    }

    info!("read {total} bytes from baidu.com");
    match std::str::from_utf8(&preview) {
        Ok(text) => info!("body preview:\n{text}"),
        Err(_) => warn!(
            "body preview is not valid UTF-8: {:?}",
            String::from_utf8_lossy(&preview)
        ),
    }
}
