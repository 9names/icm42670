//! An [embedded-hal] driver for the ICM-42670 6-axis IMU from InvenSense.
//!
//! The ICM-42670 combines a 3-axis accelerometer with a 3-axis gyroscope into a
//! single package. It has a configurable host interface which supports I²C,
//! SPI, and I3C communications. Presently this driver only supports using the
//! I²C interface.
//!
//! For additional information about this device please refer to the
//! [datasheet].
//!
//! [embedded-hal]: https://docs.rs/embedded-hal/latest/embedded_hal/
//! [datasheet]: https://3cfeqx1hf82y3xcoull08ihx-wpengine.netdna-ssl.com/wp-content/uploads/2021/07/DS-000451-ICM-42670-P-v1.0.pdf

#![no_std]

pub use accelerometer;

pub use crate::{
    config::{
        AccLpAvg,
        AccelDlpfBw,
        AccelOdr,
        AccelRange,
        Address,
        GyroLpFiltBw,
        GyroOdr,
        GyroRange,
        PowerMode,
        TempDlpfBw,
    },
    error::Error,
};

mod icm42670blocking;
mod icm42670async;
mod config;
mod error;
mod register;

/// Re-export any traits which may be required by end users
pub mod prelude {
    pub use accelerometer::{
        Accelerometer as _accelerometer_Accelerometer,
        RawAccelerometer as _accelerometer_RawAccelerometer,
    };
}

pub use icm42670blocking::Icm42670Blocking;
pub use icm42670async::Icm42670Async;
