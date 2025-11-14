use ark_ff::FftField;
use ark_poly::domain::radix2::Radix2EvaluationDomain;
use ark_poly::EvaluationDomain;

pub fn ntt_forward<F: FftField>(v: &mut Vec<F>) {
    let domain = Radix2EvaluationDomain::<F>::new(v.len()).unwrap();
    domain.fft_in_place(v);
}

pub fn ntt_inverse<F: FftField>(v: &mut Vec<F>) {
    let domain = Radix2EvaluationDomain::<F>::new(v.len()).unwrap();
    domain.ifft_in_place(v);
}
