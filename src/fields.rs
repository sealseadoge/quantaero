use ark_ff::MontConfig;
use ark_ff::{Fp64, MontBackend};

// 使用派生宏为 FqConfig 配置模数和生成元
#[derive(MontConfig)]
#[modulus = "18446744069414584321"] // 属性必须紧贴结构体定义
#[generator = "7"]
pub struct FqConfig; // 单元结构体，用于保存有限域配置

pub type Fq = Fp64<MontBackend<FqConfig, 1>>; // 定义有限域类型

