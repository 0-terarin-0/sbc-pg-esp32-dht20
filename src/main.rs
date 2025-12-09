use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::prelude::*;

fn main() -> anyhow::Result<()> {
    let peripherals = Peripherals::take().unwrap();
    let sda = peripherals.pins.gpio21;
    let scl = peripherals.pins.gpio22;
    let config = I2cConfig::new().baudrate(400.kHz().into());
    let mut i2c = I2cDriver::new(peripherals.i2c0, sda, scl, &config)?;
    const I2C_ADDRESS: u8 = 0x38;
    let cmd: [u8; 3] = [0xAC, 0x33, 0x00];
    loop {
        match i2c.write(I2C_ADDRESS, &cmd, esp_idf_hal::delay::BLOCK) {
            Ok(_) => println!("コマンドの書き込みに成功しました。"),
            Err(e) => println!("書き込みエラー: {:?}", e),
        }
        let mut buf = [0u8; 7];
        i2c.read(I2C_ADDRESS, &mut buf, 5000);
        let s_rh = ((buf[1] as u32) << 12) | ((buf[2] as u32) << 4) | ((buf[3] as u32) >> 4);
        let s_t = (((buf[3] & 0x0F) as u32) << 16) | ((buf[4] as u32) << 8) | (buf[5] as u32);
        let temp = (s_t as f32 / (2_u32.pow(20) as f32)) * 200.0 - 50.0;
        let humidity = (s_rh as f32 / 2_u32.pow(20) as f32) * 100.0;
        println!("温度: {:?}", temp);
        println!("湿度: {:?}", humidity);
        FreeRtos::delay_ms(1000);
    }
}
