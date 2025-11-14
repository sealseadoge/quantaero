mod fields; // 告诉编译器去加载 src/fields.rs
mod ntt;

#[cfg(test)]
mod tests {
    use crate::fields::Fq;
    use crate::ntt::{ntt_forward, ntt_inverse};
    use ark_ff::UniformRand;
    use ark_poly::univariate::DensePolynomial;
    use ark_poly::{DenseUVPolynomial, Polynomial}; // ← trait 引入
    use ark_std::test_rng;
    use lazy_static::lazy_static;
    use ark_ff::{Zero, One};

    // 使用lazy_static定义静态变量A和B，它们会在第一次访问时初始化
    lazy_static! {
        static ref A: Vec<Fq> = {
            let mut rng = test_rng();
            let n = 1 << 4;
            (0..n).map(|_| Fq::rand(&mut rng)).collect()
        };
        static ref B: Vec<Fq> = {
            let mut rng = test_rng();
            let n = 1 << 4;
            let mut b = A.clone(); // 这里我们直接使用A的克隆，但是注意，A已经初始化了，所以这里不会重复初始化A
            b.fill_with(|| Fq::rand(&mut rng));
            b
        };
    }

    #[test]
    fn test_with_println() {
        let x = 5;
        println!("The value of x is {}", x);
        assert_eq!(x, 5);
    }
    
    // #[test]
    // fn ntt_mul_equal_naive() {
    //     // 使用静态变量A和B，它们已经被初始化
    //     let mut a = A.clone();
    //     let mut b = B.clone();
    //     println!("a={:#?}, b={:#?}",&a,&b);
    //     // let mut rng = test_rng();
    //     // let n = 1 << 4;
    //     // let mut a = (0..n).map(|_| Fq::rand(&mut rng)).collect::<Vec<_>>();
    //     // let mut b = a.clone();
    //     // b.fill_with(|| Fq::rand(&mut rng));
    //     // 朴素乘
    //     let a_poly = DensePolynomial::from_coefficients_vec(a.clone());
    //     let b_poly = DensePolynomial::from_coefficients_vec(b.clone());
    //     let naive = &a_poly * &b_poly;
    //     println!("naive = {:#?}",naive.coeffs);
    // }
    #[test]
    fn ntt_mul_equal_naive2() {
        // 使用静态变量A和B，它们已经被初始化
        let mut a = A.clone();
        let mut b = B.clone();
        println!("a={:#?}, b={:#?}",&a,&b);
        // let mut rng = test_rng();
        // let n = 1 << 4;
        // let mut a = (0..n).map(|_| Fq::rand(&mut rng)).collect::<Vec<_>>();
        // let mut b = a.clone();
        // b.fill_with(|| Fq::rand(&mut rng));

        // 朴素乘
        let a_poly = DensePolynomial::from_coefficients_vec(a.clone());
        let b_poly = DensePolynomial::from_coefficients_vec(b.clone());
        let naive = &a_poly * &b_poly;
        println!("naive = {:#?}",naive.coeffs);

        //NTT方法需要将输入扩展到至少31的长度（下一个2的幂是32），以避免循环卷积导致的混叠效应。
        let n = a.len();
        let result_size = 2 * n;
        a.resize(result_size, Fq::zero());
        b.resize(result_size, Fq::zero());

        // NTT 乘
        ntt_forward(&mut a);
        ntt_forward(&mut b);
        let mut c: Vec<_> = a.iter().zip(b.iter()).map(|(x, y)| *x * y).collect();
        ntt_inverse(&mut c);
        // 截断到有效长度（2n-1 = 31）
        c.truncate(2 * n - 1);
        println!("c = {:#?}",c);

        assert_eq!(naive.coeffs, c);
    }

    #[test]
    fn field_operations() {
        let a = Fq::from(5);
        let b = Fq::from(3);
        assert_eq!(a * b, Fq::from(15)); // 验证基本算术
    } 

    #[test]
    fn ntt_basic() {
        let n = 4;
        let mut data = vec![Fq::from(1), Fq::from(2), Fq::from(3), Fq::from(4)];
        let original = data.clone();
        
        ntt_forward(&mut data);
        ntt_inverse(&mut data);
        // 逆变换后应该恢复原数据
        for i in 0..n {
            assert_eq!(original[i], data[i], "Mismatch at index {}", i);
        }
    }
}
