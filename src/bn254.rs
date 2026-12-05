use crate::params::decode_constants;
use crate::poseidon;
use starkom_bn254::Scalar;
use std::sync::LazyLock;

/// Poseidon configuration for the BN254 scalar field using the x^5 S-box.
pub struct Bn254ConfigX5<const T: usize> {}

impl poseidon::Config<Scalar, 3> for Bn254ConfigX5<3> {
    fn num_full_rounds_per_side() -> usize {
        4
    }

    fn num_partial_rounds() -> usize {
        56
    }

    fn alpha() -> usize {
        5
    }

    fn get_round_constants() -> &'static [Scalar] {
        static ROUND_CONSTANTS: LazyLock<[Scalar; 192]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/arc_t3_x5.bin");
            decode_constants::<Scalar, 192>(bytes)
        });
        &*ROUND_CONSTANTS
    }

    fn get_mds_matrix() -> &'static [Scalar] {
        static MATRIX: LazyLock<[Scalar; 9]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/mds_t3_x5.bin");
            decode_constants::<Scalar, 9>(bytes)
        });
        &*MATRIX
    }
}

impl poseidon::Config<Scalar, 4> for Bn254ConfigX5<4> {
    fn num_full_rounds_per_side() -> usize {
        4
    }

    fn num_partial_rounds() -> usize {
        56
    }

    fn alpha() -> usize {
        5
    }

    fn get_round_constants() -> &'static [Scalar] {
        static ROUND_CONSTANTS: LazyLock<[Scalar; 256]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/arc_t4_x5.bin");
            decode_constants::<Scalar, 256>(bytes)
        });
        &*ROUND_CONSTANTS
    }

    fn get_mds_matrix() -> &'static [Scalar] {
        static MATRIX: LazyLock<[Scalar; 16]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/mds_t4_x5.bin");
            decode_constants::<Scalar, 16>(bytes)
        });
        &*MATRIX
    }
}

impl poseidon::Config<Scalar, 5> for Bn254ConfigX5<5> {
    fn num_full_rounds_per_side() -> usize {
        4
    }

    fn num_partial_rounds() -> usize {
        56
    }

    fn alpha() -> usize {
        5
    }

    fn get_round_constants() -> &'static [Scalar] {
        static ROUND_CONSTANTS: LazyLock<[Scalar; 320]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/arc_t5_x5.bin");
            decode_constants::<Scalar, 320>(bytes)
        });
        &*ROUND_CONSTANTS
    }

    fn get_mds_matrix() -> &'static [Scalar] {
        static MATRIX: LazyLock<[Scalar; 25]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/mds_t5_x5.bin");
            decode_constants::<Scalar, 25>(bytes)
        });
        &*MATRIX
    }
}

/// Poseidon configuration for BN254 with T=3 and x^5 S-box.
pub type Bn254ConfigT3X5 = Bn254ConfigX5<3>;

/// Poseidon configuration for BN254 with T=4 and x^5 S-box.
pub type Bn254ConfigT4X5 = Bn254ConfigX5<4>;

/// Poseidon configuration for BN254 with T=5 and x^5 S-box.
pub type Bn254ConfigT5X5 = Bn254ConfigX5<5>;

/// Poseidon configuration for the BN254 field using the x^7 S-box.
pub struct Bn254ConfigX7<const T: usize> {}

impl poseidon::Config<Scalar, 3> for Bn254ConfigX7<3> {
    fn num_full_rounds_per_side() -> usize {
        4
    }

    fn num_partial_rounds() -> usize {
        46
    }

    fn alpha() -> usize {
        7
    }

    fn get_round_constants() -> &'static [Scalar] {
        static ROUND_CONSTANTS: LazyLock<[Scalar; 162]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/arc_t3_x7.bin");
            decode_constants::<Scalar, 162>(bytes)
        });
        &*ROUND_CONSTANTS
    }

    fn get_mds_matrix() -> &'static [Scalar] {
        static MATRIX: LazyLock<[Scalar; 9]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/mds_t3_x7.bin");
            decode_constants::<Scalar, 9>(bytes)
        });
        &*MATRIX
    }
}

impl poseidon::Config<Scalar, 4> for Bn254ConfigX7<4> {
    fn num_full_rounds_per_side() -> usize {
        4
    }

    fn num_partial_rounds() -> usize {
        46
    }

    fn alpha() -> usize {
        7
    }

    fn get_round_constants() -> &'static [Scalar] {
        static ROUND_CONSTANTS: LazyLock<[Scalar; 216]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/arc_t4_x7.bin");
            decode_constants::<Scalar, 216>(bytes)
        });
        &*ROUND_CONSTANTS
    }

    fn get_mds_matrix() -> &'static [Scalar] {
        static MATRIX: LazyLock<[Scalar; 16]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/mds_t4_x7.bin");
            decode_constants::<Scalar, 16>(bytes)
        });
        &*MATRIX
    }
}

impl poseidon::Config<Scalar, 5> for Bn254ConfigX7<5> {
    fn num_full_rounds_per_side() -> usize {
        4
    }

    fn num_partial_rounds() -> usize {
        46
    }

    fn alpha() -> usize {
        7
    }

    fn get_round_constants() -> &'static [Scalar] {
        static ROUND_CONSTANTS: LazyLock<[Scalar; 270]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/arc_t5_x7.bin");
            decode_constants::<Scalar, 270>(bytes)
        });
        &*ROUND_CONSTANTS
    }

    fn get_mds_matrix() -> &'static [Scalar] {
        static MATRIX: LazyLock<[Scalar; 25]> = LazyLock::new(|| {
            let bytes = include_bytes!("../params/bn254/mds_t5_x7.bin");
            decode_constants::<Scalar, 25>(bytes)
        });
        &*MATRIX
    }
}

/// Poseidon configuration for BN254 with T=3 and x^7 S-box.
pub type Bn254ConfigT3X7 = Bn254ConfigX7<3>;

/// Poseidon configuration for BN254 with T=4 and x^7 S-box.
pub type Bn254ConfigT4X7 = Bn254ConfigX7<4>;

/// Poseidon configuration for BN254 with T=5 and x^7 S-box.
pub type Bn254ConfigT5X7 = Bn254ConfigX7<5>;

#[cfg(test)]
mod tests {
    use super::*;
    use starkom_bn254::{from_const, parse_scalar};
    use starkom_ff::Field;

    const DST: Scalar = Scalar::ZERO;

    fn hash_t3_x5(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> [Scalar; 2] {
        poseidon::hash::<Bn254ConfigT3X5, Scalar, 3, 2, 1>([dst], inputs)
    }

    fn hash_t3_x5_0(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> Scalar {
        poseidon::hash0::<Bn254ConfigT3X5, Scalar, 3, 2, 1>([dst], inputs)
    }

    fn hash_t4_x5(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> [Scalar; 3] {
        poseidon::hash::<Bn254ConfigT4X5, Scalar, 4, 3, 1>([dst], inputs)
    }

    fn hash_t4_x5_0(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> Scalar {
        poseidon::hash0::<Bn254ConfigT4X5, Scalar, 4, 3, 1>([dst], inputs)
    }

    fn hash_t5_x5(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> [Scalar; 4] {
        poseidon::hash::<Bn254ConfigT5X5, Scalar, 5, 4, 1>([dst], inputs)
    }

    fn hash_t5_x5_0(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> Scalar {
        poseidon::hash0::<Bn254ConfigT5X5, Scalar, 5, 4, 1>([dst], inputs)
    }

    fn hash_t3_x7(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> [Scalar; 2] {
        poseidon::hash::<Bn254ConfigT3X7, Scalar, 3, 2, 1>([dst], inputs)
    }

    fn hash_t3_x7_0(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> Scalar {
        poseidon::hash0::<Bn254ConfigT3X7, Scalar, 3, 2, 1>([dst], inputs)
    }

    fn hash_t4_x7(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> [Scalar; 3] {
        poseidon::hash::<Bn254ConfigT4X7, Scalar, 4, 3, 1>([dst], inputs)
    }

    fn hash_t4_x7_0(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> Scalar {
        poseidon::hash0::<Bn254ConfigT4X7, Scalar, 4, 3, 1>([dst], inputs)
    }

    fn hash_t5_x7(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> [Scalar; 4] {
        poseidon::hash::<Bn254ConfigT5X7, Scalar, 5, 4, 1>([dst], inputs)
    }

    fn hash_t5_x7_0(dst: Scalar, inputs: impl IntoIterator<Item = Scalar>) -> Scalar {
        poseidon::hash0::<Bn254ConfigT5X7, Scalar, 5, 4, 1>([dst], inputs)
    }

    #[test]
    fn test_permutation_t3_x5() {
        assert_eq!(
            poseidon::permutation::<Bn254ConfigT3X5, Scalar, 3>([
                from_const(0),
                from_const(1),
                from_const(2),
            ]),
            [
                parse_scalar("0x1c1e457a6ef28389aa023b17aa23a8bd43abdb381d28b59e62dba7cde8321155"),
                parse_scalar("0x01d23eabcf873cf73fb12b28cb99bc88f27e7fc4ef7076bd18462d4efc907340"),
                parse_scalar("0x179e2b28b7cffb8b989f97aa8391baec323adad97de4e6f57bee6a76408b5f87"),
            ]
        );
    }

    #[test]
    fn test_permutation_t4_x5() {
        assert_eq!(
            poseidon::permutation::<Bn254ConfigT4X5, Scalar, 4>([
                from_const(0),
                from_const(1),
                from_const(2),
                from_const(3),
            ]),
            [
                parse_scalar("0x0e7732d89e6939c0ff03d5e58dab6302f3230e269dc5b968f725df34ab36d732"),
                parse_scalar("0x07b0b86b41ec7fdfe6c17ee6ccdddce4e47e748e493e542f9a435b0dde022a0d"),
                parse_scalar("0x04362e50fcc8be421898d47ace20eab18b0a6efab0e12ade49f2df609fec4209"),
                parse_scalar("0x1a779bd9781d3a8354eae5ed74e7fa44fa0e458e45a1407524bddf3b9f2bf2d7"),
            ]
        );
    }

    #[test]
    fn test_permutation_t5_x5() {
        assert_eq!(
            poseidon::permutation::<Bn254ConfigT5X5, Scalar, 5>([
                from_const(0),
                from_const(1),
                from_const(2),
                from_const(3),
                from_const(4),
            ]),
            [
                parse_scalar("0x01017f2de88b0fd4df3eb0f31e9e045aa7697372c0be80aa863de7145bc6b345"),
                parse_scalar("0x1843d38d21f7ef0ae84b8b9009053d7cb54999de1f54c79db0b021ba272a6749"),
                parse_scalar("0x1857a3363933c88cd11b8d61a8463b648b5afe56254f48a3c320f91eca52bf82"),
                parse_scalar("0x0ba9743ae4636bfa21e496afe441148c806e2cb972318faa78cc3ad9784a3f0c"),
                parse_scalar("0x179dc6d9c37a4cf8b5d0fd81f7d4c32962c39e0d809970bd680f92ec9f556428"),
            ]
        );
    }

    #[test]
    fn test_permutation_t3_x7() {
        assert_eq!(
            poseidon::permutation::<Bn254ConfigT3X7, Scalar, 3>([
                from_const(0),
                from_const(1),
                from_const(2),
            ]),
            [
                parse_scalar("0x001cb486b0620c454d340a05aa140614d0b962e48697098e8223f6e906c1beb9"),
                parse_scalar("0x2cafcfe0fd3a1f234421a7f30b17be13fd04a80a20c122424f6bb6675a9fd011"),
                parse_scalar("0x191f89029545afc4250d64b99b1a7d2201145fc2425372f372414e0f4f270355"),
            ]
        );
    }

    #[test]
    fn test_permutation_t4_x7() {
        assert_eq!(
            poseidon::permutation::<Bn254ConfigT4X7, Scalar, 4>([
                from_const(0),
                from_const(1),
                from_const(2),
                from_const(3),
            ]),
            [
                parse_scalar("0x2c379262273695e3f990d636a85ade9c6a86bfd78d1cc812402b846883c9cedd"),
                parse_scalar("0x0ad6c722fcf022b71ee018d361a162a86f5ef9cf81ffefacf81c7f5a339d4ab8"),
                parse_scalar("0x2b5d56c5bcaf2869bea4ee859eecf229688f18e6e74b8465cc6c263bf09ee633"),
                parse_scalar("0x0678ede3a706851f4d03b48130ed8fa83d99b38a82dd95b565ae22478d24d581"),
            ]
        );
    }

    #[test]
    fn test_permutation_t5_x7() {
        assert_eq!(
            poseidon::permutation::<Bn254ConfigT5X7, Scalar, 5>([
                from_const(0),
                from_const(1),
                from_const(2),
                from_const(3),
                from_const(4),
            ]),
            [
                parse_scalar("0x22497dd6143bfcbff374bed9406c5a678a6514194e6b26205361b3041f0c7e5d"),
                parse_scalar("0x232ac3eca4a8f5e68abf9e3cd96a9867a1a52f5a2b978bd6525e572631ff2bcc"),
                parse_scalar("0x175680e9da78ce53a9a2018a35bd38651df0a9a7b9321c128e103847544df3a5"),
                parse_scalar("0x04765d7e303f43147de7d3fc32a461c414673c29a21cccda951d0e603a363759"),
                parse_scalar("0x0ed42612a2592d78f2ac1d8c2b8694687e707eed706a200c8b8924ae0b49f128"),
            ]
        );
    }

    #[test]
    fn test_capacity_dst_t3() {
        assert_eq!(
            hash_t3_x5(DST, [from_const(0), from_const(1)]),
            [
                parse_scalar("0x253c6d6ad6c188b7a5bfa5c39af96c410fdc12a076cb680870c2d9e7d4787f50"),
                parse_scalar("0x2af2ed1c9b2652bd81834197d0cee2fffa753302ebecf13c7984da368b272389"),
            ]
        );
        assert_eq!(
            hash_t3_x5(from_const(2), [from_const(0), from_const(1)]),
            [
                parse_scalar("0x1c1e457a6ef28389aa023b17aa23a8bd43abdb381d28b59e62dba7cde8321155"),
                parse_scalar("0x01d23eabcf873cf73fb12b28cb99bc88f27e7fc4ef7076bd18462d4efc907340"),
            ]
        );
    }

    #[test]
    fn test_capacity_dst_t4() {
        assert_eq!(
            hash_t4_x5(DST, [from_const(0), from_const(1), from_const(2)]),
            [
                parse_scalar("0x1e9488a2e6c651a72103a84419a8e6807a56f539ddf5487be947e1f93553810a"),
                parse_scalar("0x230313958511062c1db4ebffee687b4b94a34c83203e147ee3b8a4e30b1e02b6"),
                parse_scalar("0x0be5e361e4b3a6308c349d9306faa6df066de022b25bb4076ba3d717bfcf251e"),
            ]
        );
        assert_eq!(
            hash_t4_x5(from_const(3), [from_const(0), from_const(1), from_const(2)]),
            [
                parse_scalar("0x0e7732d89e6939c0ff03d5e58dab6302f3230e269dc5b968f725df34ab36d732"),
                parse_scalar("0x07b0b86b41ec7fdfe6c17ee6ccdddce4e47e748e493e542f9a435b0dde022a0d"),
                parse_scalar("0x04362e50fcc8be421898d47ace20eab18b0a6efab0e12ade49f2df609fec4209"),
            ]
        );
    }

    #[test]
    fn test_capacity_dst_t5() {
        assert_eq!(
            hash_t5_x5(
                DST,
                [from_const(0), from_const(1), from_const(2), from_const(3)]
            ),
            [
                parse_scalar("0x2d16c790856c4d21c10b94a3899f608553a56b9efe839661b2b212daf79913a3"),
                parse_scalar("0x097269dd58a5eacd51b27c2dd4f9799c9bc22b23dba09439d281702d6138b040"),
                parse_scalar("0x0087a7c6716778bde921695f758f07a5183071215592ca4ff4b190321713b24c"),
                parse_scalar("0x2ec6331e2cccd833afe07eb421244bbca02c7797976ba071c637223a6cdbcdef"),
            ]
        );
        assert_eq!(
            hash_t5_x5(
                from_const(4),
                [from_const(0), from_const(1), from_const(2), from_const(3)]
            ),
            [
                parse_scalar("0x01017f2de88b0fd4df3eb0f31e9e045aa7697372c0be80aa863de7145bc6b345"),
                parse_scalar("0x1843d38d21f7ef0ae84b8b9009053d7cb54999de1f54c79db0b021ba272a6749"),
                parse_scalar("0x1857a3363933c88cd11b8d61a8463b648b5afe56254f48a3c320f91eca52bf82"),
                parse_scalar("0x0ba9743ae4636bfa21e496afe441148c806e2cb972318faa78cc3ad9784a3f0c"),
            ]
        );
    }

    #[test]
    fn test_hash_t3_x5_1() {
        assert_eq!(
            hash_t3_x5(DST, [from_const(42)]),
            [
                parse_scalar("0x2cc1239288ac9dac7d62929d89679e90975f421e4b1b607045db2d313efde016"),
                parse_scalar("0x1d3a7b820935043ddb7747abec8d0db0dc4eee62dae90ce4ebb4c34e590edd4f"),
            ]
        );
        assert_eq!(
            hash_t3_x5_0(DST, [from_const(42)]),
            parse_scalar("0x2cc1239288ac9dac7d62929d89679e90975f421e4b1b607045db2d313efde016")
        );
        assert_eq!(
            hash_t3_x5(from_const(42), [from_const(42)]),
            [
                parse_scalar("0x02393241c631f817a6de9acdbfd6486625c5e6f5458514f0fcccbb5b55347f73"),
                parse_scalar("0x2982f5de4cd67bb187c820078433733465d2ba8ab70f850e4b7d9d3e4b754fdc"),
            ]
        );
        assert_eq!(
            hash_t3_x5_0(from_const(42), [from_const(42)]),
            parse_scalar("0x02393241c631f817a6de9acdbfd6486625c5e6f5458514f0fcccbb5b55347f73")
        );
    }

    #[test]
    fn test_hash_t3_x5_2() {
        assert_eq!(
            hash_t3_x5(DST, [from_const(1), from_const(2)]),
            [
                parse_scalar("0x246ffac802a7a62c0929a81c25c5f3e7034c393055cd4c6c32971dcf3bc3fbf8"),
                parse_scalar("0x22402c3ff667b1ade54c3ab13adba8534108ce023377e4a814c026a70119e06a"),
            ]
        );
        assert_eq!(
            hash_t3_x5_0(DST, [from_const(1), from_const(2)]),
            parse_scalar("0x246ffac802a7a62c0929a81c25c5f3e7034c393055cd4c6c32971dcf3bc3fbf8")
        );
    }

    #[test]
    fn test_hash_t3_x5_3() {
        assert_eq!(
            hash_t3_x5(DST, [from_const(3), from_const(4), from_const(5)]),
            [
                parse_scalar("0x1989e3d41c59e819621ed1144017f90b7f36e65ec7c62a79af22b5b18e0b3772"),
                parse_scalar("0x1728a3aa811f53dcc2c36c05071d5575112d73f4df01155ff2fe2eabef1eb88b"),
            ]
        );
        assert_eq!(
            hash_t3_x5_0(DST, [from_const(3), from_const(4), from_const(5)]),
            parse_scalar("0x1989e3d41c59e819621ed1144017f90b7f36e65ec7c62a79af22b5b18e0b3772")
        );
    }

    #[test]
    fn test_hash_t3_x5_4() {
        assert_eq!(
            hash_t3_x5(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            [
                parse_scalar("0x2d26df6ef6dd315638c0fc3099d08add330b52ebddc97a47b360c15495b03b82"),
                parse_scalar("0x041bcbacc591898ef40dbb49ef18085e99fa5b1356a38cd08b87dd4ee824b6ba"),
            ]
        );
        assert_eq!(
            hash_t3_x5_0(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            parse_scalar("0x2d26df6ef6dd315638c0fc3099d08add330b52ebddc97a47b360c15495b03b82")
        );
    }

    #[test]
    fn test_hash_t3_x5_5() {
        assert_eq!(
            hash_t3_x5(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            [
                parse_scalar("0x13a7b842420a0590e08af20f78ae7ea56597075ae93ad9e3d59f7b3f82f36d50"),
                parse_scalar("0x1f7d57719680166ddece7409a426810035e0966f54587a00335a66424f80e499"),
            ]
        );
        assert_eq!(
            hash_t3_x5_0(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            parse_scalar("0x13a7b842420a0590e08af20f78ae7ea56597075ae93ad9e3d59f7b3f82f36d50")
        );
    }

    #[test]
    fn test_hash_t4_x5_1() {
        assert_eq!(
            hash_t4_x5(DST, [from_const(42)]),
            [
                parse_scalar("0x2215532cce6b98f1fb04df74e8103ea8c45aab454d829005904d91c7de799daf"),
                parse_scalar("0x21223bcbdacaec5a66d1e07f799705db14fde89b602d8381872897404135c2de"),
                parse_scalar("0x04d12942cc889b7f31fd5413e4cdb402a8ba005c94858394889b812c0173ea71"),
            ]
        );
        assert_eq!(
            hash_t4_x5_0(DST, [from_const(42)]),
            parse_scalar("0x2215532cce6b98f1fb04df74e8103ea8c45aab454d829005904d91c7de799daf")
        );
        assert_eq!(
            hash_t4_x5(from_const(42), [from_const(42)]),
            [
                parse_scalar("0x264f8818dfc5d0fcf0953ff9c2f85c65667decf468e630b6a2422a50b959d2d5"),
                parse_scalar("0x2023b9133cadf80ea50b48a200ef6b80ecb97b5f2fc5e8fd39b210f024324341"),
                parse_scalar("0x2e675f3829546974c3a545c6af1b1ddf0a5df1ff744a9b1ce4aa3c992da30d6d"),
            ]
        );
        assert_eq!(
            hash_t4_x5_0(from_const(42), [from_const(42)]),
            parse_scalar("0x264f8818dfc5d0fcf0953ff9c2f85c65667decf468e630b6a2422a50b959d2d5")
        );
    }

    #[test]
    fn test_hash_t4_x5_2() {
        assert_eq!(
            hash_t4_x5(DST, [from_const(1), from_const(2)]),
            [
                parse_scalar("0x1252b4fbcee5c9c4fffe170c7e7081ed57482e4140db48f40ea42a7677ebad80"),
                parse_scalar("0x22e5129f7d44ecf618ffc74dac523fa727f88b0c3ec1c8a9ffc043e93980bb84"),
                parse_scalar("0x12798c76f13c06a418a638c4cdc764ac337054cb360fd93a6aeeefe9d812bcc3"),
            ]
        );
        assert_eq!(
            hash_t4_x5_0(DST, [from_const(1), from_const(2)]),
            parse_scalar("0x1252b4fbcee5c9c4fffe170c7e7081ed57482e4140db48f40ea42a7677ebad80")
        );
    }

    #[test]
    fn test_hash_t4_x5_3() {
        assert_eq!(
            hash_t4_x5(DST, [from_const(3), from_const(4), from_const(5)]),
            [
                parse_scalar("0x1cabed05a1a8c08c90dfe2dc3bccb30e3fb4b61c368d07ab2f7401dfc3b7ed92"),
                parse_scalar("0x087519b6bcc5af3263f296f86104686cf4855f67e279cbae057f9523c6692cc5"),
                parse_scalar("0x243055cfbb17781c151932c098983c4c7b2a6916ad4c1f1972a196614032368c"),
            ]
        );
        assert_eq!(
            hash_t4_x5_0(DST, [from_const(3), from_const(4), from_const(5)]),
            parse_scalar("0x1cabed05a1a8c08c90dfe2dc3bccb30e3fb4b61c368d07ab2f7401dfc3b7ed92")
        );
    }

    #[test]
    fn test_hash_t4_x5_4() {
        assert_eq!(
            hash_t4_x5(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            [
                parse_scalar("0x0ee1b2629d854018cb902de1340731a250642de0f56a9f5280fd6b1a14baa833"),
                parse_scalar("0x0d74473e3a86c4af7e6dc70929d58025695677c44c0b6af6bba38de341912baa"),
                parse_scalar("0x025c790c7ec458cd8f811a8524cacad3e075488c397927f2a9fde9d290da77cc"),
            ]
        );
        assert_eq!(
            hash_t4_x5_0(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            parse_scalar("0x0ee1b2629d854018cb902de1340731a250642de0f56a9f5280fd6b1a14baa833")
        );
    }

    #[test]
    fn test_hash_t4_x5_5() {
        assert_eq!(
            hash_t4_x5(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            [
                parse_scalar("0x048a4c8423ee779bbb08568c915690f79b480129c5a2766291656a8fdbe2193f"),
                parse_scalar("0x02903660d94dbe6c9b9adc6288659ae02a0eae47d93f65830d21eb71563a8a2e"),
                parse_scalar("0x22c94f0ed348c10d564c39e1c1a6d13b651b0c6dd09ce61f851810cbe99437b8"),
            ]
        );
        assert_eq!(
            hash_t4_x5_0(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            parse_scalar("0x048a4c8423ee779bbb08568c915690f79b480129c5a2766291656a8fdbe2193f")
        );
    }

    #[test]
    fn test_hash_t5_x5_1() {
        assert_eq!(
            hash_t5_x5(DST, [from_const(42)]),
            [
                parse_scalar("0x0f3382dc55cf805eb4bd077a71c4d392cd3bacf019b86f02e15ab4e72cd71efa"),
                parse_scalar("0x0b9eb59d0a596f1ecc56da3992f009455ab4afe2ba95ef253760c503de8570e8"),
                parse_scalar("0x0e1fbd101aea3b39b1c84518418bc225e92046233749690ceadd8df76596b169"),
                parse_scalar("0x0b2a4c99746f120c8f6709af8a40cab68f4fb96a72eb494590fd36852edc7c03"),
            ]
        );
        assert_eq!(
            hash_t5_x5_0(DST, [from_const(42)]),
            parse_scalar("0x0f3382dc55cf805eb4bd077a71c4d392cd3bacf019b86f02e15ab4e72cd71efa")
        );
        assert_eq!(
            hash_t5_x5(from_const(42), [from_const(42)]),
            [
                parse_scalar("0x165559d8c70f438c111251e88cf5e48a32eae4923c36e5cbe0c46048f8978e10"),
                parse_scalar("0x29d8d5bd111b1bab87fcc4603b8139af4391072869c033870fef8775578cb356"),
                parse_scalar("0x262c17b4e8b249f938ca9acbe01aa30ab8b74e1505b1acc74acefa2c5e27940b"),
                parse_scalar("0x2e7ddbaef4c1a494cd8df5880f55dfb4faec7f01dabfc2a8241fb33370661560"),
            ]
        );
        assert_eq!(
            hash_t5_x5_0(from_const(42), [from_const(42)]),
            parse_scalar("0x165559d8c70f438c111251e88cf5e48a32eae4923c36e5cbe0c46048f8978e10")
        );
    }

    #[test]
    fn test_hash_t5_x5_2() {
        assert_eq!(
            hash_t5_x5(DST, [from_const(1), from_const(2)]),
            [
                parse_scalar("0x276ca67f52c64732e46332a7fd3e6e4957bdf2be495f30cb6c8c0a2d98dac352"),
                parse_scalar("0x1496b8c9d39d1921fe135b5c73464d0857321a9e7f44090279deb848e562a6f7"),
                parse_scalar("0x1f69f747e43e28f43578a7741c9f02283c2d7b2d74ef6a6ba102ff9580d51f8e"),
                parse_scalar("0x1f0d7809c5a8d8421f50b66ddd744d3f2d135d279d7c69be8fe093ef758cbb25"),
            ]
        );
        assert_eq!(
            hash_t5_x5_0(DST, [from_const(1), from_const(2)]),
            parse_scalar("0x276ca67f52c64732e46332a7fd3e6e4957bdf2be495f30cb6c8c0a2d98dac352")
        );
    }

    #[test]
    fn test_hash_t5_x5_3() {
        assert_eq!(
            hash_t5_x5(DST, [from_const(3), from_const(4), from_const(5)]),
            [
                parse_scalar("0x179ea66c9ab8146bfacd1d63371824c3c56f2500a26ffc3e0850c0abf183cd32"),
                parse_scalar("0x26d38593707016018a89acb3457f5a814cca6c3e208fe62402982661eca4292e"),
                parse_scalar("0x07a5c5f2161ee697cda000a20ca437d9c9ddcd10cd8fac3dbd94323b460dc39f"),
                parse_scalar("0x246eb1c9b18494fbb0f5d22a40094027ab2eb7596f138743c4792641ea853d64"),
            ]
        );
        assert_eq!(
            hash_t5_x5_0(DST, [from_const(3), from_const(4), from_const(5)]),
            parse_scalar("0x179ea66c9ab8146bfacd1d63371824c3c56f2500a26ffc3e0850c0abf183cd32")
        );
    }

    #[test]
    fn test_hash_t5_x5_4() {
        assert_eq!(
            hash_t5_x5(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            [
                parse_scalar("0x1b688f249b822f0c598cd960ac7e864ac77f261db052ad7322c92f9f6645e17d"),
                parse_scalar("0x153686c595b896c348e60dba51c298332b7bbcc35cf285a62d02428cda142bac"),
                parse_scalar("0x16eba49c6c289b065fdcea749d2f89f10a8402ab7c991e57842f0dd604acc792"),
                parse_scalar("0x11009827a70e754dd3eea416acf5d20a163b75084e565087abe51d2ad92de899"),
            ]
        );
        assert_eq!(
            hash_t5_x5_0(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            parse_scalar("0x1b688f249b822f0c598cd960ac7e864ac77f261db052ad7322c92f9f6645e17d")
        );
    }

    #[test]
    fn test_hash_t5_x5_5() {
        assert_eq!(
            hash_t5_x5(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14)
                ]
            ),
            [
                parse_scalar("0x2d33b0c88ea4052fedbd81bff798f04b82fcb5668bacffa1064173aee1e1b7f5"),
                parse_scalar("0x21d9909423b7a266b73c00bdd21c0bbc43c2d3e98be7e3d43ce2613e60b569d0"),
                parse_scalar("0x11850500dd9c99f098c32c612617e0cb4923969cbebe574c03fe414d07953c86"),
                parse_scalar("0x2083138b58226b79c123748248aec7abe5d241bbf575d625539e22be908c4d69"),
            ]
        );
        assert_eq!(
            hash_t5_x5_0(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14)
                ]
            ),
            parse_scalar("0x2d33b0c88ea4052fedbd81bff798f04b82fcb5668bacffa1064173aee1e1b7f5")
        );
    }

    #[test]
    fn test_hash_t3_x7_1() {
        assert_eq!(
            hash_t3_x7(DST, [from_const(42)]),
            [
                parse_scalar("0x301dda5423baa882e1328994814e700cfcba6c02c0b20c2ac6265c7ca28afcff"),
                parse_scalar("0x200907bb3a653e3eb0af831aeb6ae7ad27a3107808c14cabbfc8fb7fce685815"),
            ]
        );
        assert_eq!(
            hash_t3_x7_0(DST, [from_const(42)]),
            parse_scalar("0x301dda5423baa882e1328994814e700cfcba6c02c0b20c2ac6265c7ca28afcff")
        );
        assert_eq!(
            hash_t3_x7(from_const(42), [from_const(42)]),
            [
                parse_scalar("0x15da0664de3917e0e4b0196c48f3108ce177806d40bfbc84958e408324f58e55"),
                parse_scalar("0x103621f76e4e6f3d5911918ddf63e8ec3619a27fe59a7b1a0ba49951d06c43c5"),
            ]
        );
        assert_eq!(
            hash_t3_x7_0(from_const(42), [from_const(42)]),
            parse_scalar("0x15da0664de3917e0e4b0196c48f3108ce177806d40bfbc84958e408324f58e55")
        );
    }

    #[test]
    fn test_hash_t3_x7_2() {
        assert_eq!(
            hash_t3_x7(DST, [from_const(1), from_const(2)]),
            [
                parse_scalar("0x1f178743a7a2945632206469aa1328b3514c90a8d63237f150f747ea76a808ef"),
                parse_scalar("0x0179252c2f5d402dbbbb180892b933449bca5ab67357b005bfc597121ebc8cc7"),
            ]
        );
        assert_eq!(
            hash_t3_x7_0(DST, [from_const(1), from_const(2)]),
            parse_scalar("0x1f178743a7a2945632206469aa1328b3514c90a8d63237f150f747ea76a808ef")
        );
    }

    #[test]
    fn test_hash_t3_x7_3() {
        assert_eq!(
            hash_t3_x7(DST, [from_const(3), from_const(4), from_const(5)]),
            [
                parse_scalar("0x0db933187dc4aee6250d1f34e1ae876ec8e12a989fbdda89b6a211129fafb40d"),
                parse_scalar("0x143b9b1689cb4335f3d8ab67b06b662e394e7fa2eaf967e10a348efd5ab05956"),
            ]
        );
        assert_eq!(
            hash_t3_x7_0(DST, [from_const(3), from_const(4), from_const(5)]),
            parse_scalar("0x0db933187dc4aee6250d1f34e1ae876ec8e12a989fbdda89b6a211129fafb40d")
        );
    }

    #[test]
    fn test_hash_t3_x7_4() {
        assert_eq!(
            hash_t3_x7(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            [
                parse_scalar("0x3038f9e5ba47cf12a188d90e73fef9454256031dee6b58fb5e22f6b1b384f54d"),
                parse_scalar("0x2e5ec444a5d188d871e8444d2992ff725556d0110b63d02ef7c687dee62e6c8f"),
            ]
        );
        assert_eq!(
            hash_t3_x7_0(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            parse_scalar("0x3038f9e5ba47cf12a188d90e73fef9454256031dee6b58fb5e22f6b1b384f54d")
        );
    }

    #[test]
    fn test_hash_t3_x7_5() {
        assert_eq!(
            hash_t3_x7(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            [
                parse_scalar("0x2893021fd798bdb72681d2636f5f19a4cb617f6e7df139ac7df2ba1432407949"),
                parse_scalar("0x10fcf70933e34a4522ed926d5d56043dc3a7ada998fca5aedc915ef717bdedfd"),
            ]
        );
        assert_eq!(
            hash_t3_x7_0(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            parse_scalar("0x2893021fd798bdb72681d2636f5f19a4cb617f6e7df139ac7df2ba1432407949")
        );
    }

    #[test]
    fn test_hash_t4_x7_1() {
        assert_eq!(
            hash_t4_x7(DST, [from_const(42)]),
            [
                parse_scalar("0x0088258342360c08a8c4d9717f66bcf581ed26bad3fa289448ecd940a3b9e5b0"),
                parse_scalar("0x023a1dde304193324b953b5425085ea4682cab46306b453d5cc0868775a8d820"),
                parse_scalar("0x0c0b44a43f58e09f7e189584d7063250f5fbf6a5afd00d44a06b1871fa4e969b"),
            ]
        );
        assert_eq!(
            hash_t4_x7_0(DST, [from_const(42)]),
            parse_scalar("0x0088258342360c08a8c4d9717f66bcf581ed26bad3fa289448ecd940a3b9e5b0")
        );
        assert_eq!(
            hash_t4_x7(from_const(42), [from_const(42)]),
            [
                parse_scalar("0x0306e2462a4e74a65587ecb9dd491ea2deeeb04eb88837fdec6319c780146c3d"),
                parse_scalar("0x01a7b1a423cfeee14677354fe7aeee3968b0cceeffa849aa5189500342d9f81c"),
                parse_scalar("0x0625720205e1b45a13fbdb856cc7fbbc50a2a72ab4af5ad8d9295a80ab39fc2d"),
            ]
        );
        assert_eq!(
            hash_t4_x7_0(from_const(42), [from_const(42)]),
            parse_scalar("0x0306e2462a4e74a65587ecb9dd491ea2deeeb04eb88837fdec6319c780146c3d")
        );
    }

    #[test]
    fn test_hash_t4_x7_2() {
        assert_eq!(
            hash_t4_x7(DST, [from_const(1), from_const(2)]),
            [
                parse_scalar("0x1ff435e0302bf7d1fd0774a18c5b4d9a7af0d8b7f341fc7e69aa8372369e9039"),
                parse_scalar("0x2918ea5aeccc985a95e088fdf1b9ff47c3567cf26c9ee9fd5e5169fecae8ea12"),
                parse_scalar("0x0b267086ccf5199ea7e77bc6571aeab32373418702194adf8ccdf58a2a460809"),
            ]
        );
        assert_eq!(
            hash_t4_x7_0(DST, [from_const(1), from_const(2)]),
            parse_scalar("0x1ff435e0302bf7d1fd0774a18c5b4d9a7af0d8b7f341fc7e69aa8372369e9039")
        );
    }

    #[test]
    fn test_hash_t4_x7_3() {
        assert_eq!(
            hash_t4_x7(DST, [from_const(3), from_const(4), from_const(5)]),
            [
                parse_scalar("0x21276853be84c747ade9e7f4866baa98f9b8c6a66c4a9309a8fb26e2bedd361d"),
                parse_scalar("0x0dff18c9104a63c13bff41b2b01b47fa9b346919efb4daf6060ca96e35c5c5ab"),
                parse_scalar("0x1a323cff51803decda97ac790f966920cb95165e460bc3b7c097912548ee8a6d"),
            ]
        );
        assert_eq!(
            hash_t4_x7_0(DST, [from_const(3), from_const(4), from_const(5)]),
            parse_scalar("0x21276853be84c747ade9e7f4866baa98f9b8c6a66c4a9309a8fb26e2bedd361d")
        );
    }

    #[test]
    fn test_hash_t4_x7_4() {
        assert_eq!(
            hash_t4_x7(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            [
                parse_scalar("0x0a2e0b6410af19d7b4e4faea251e2802b0a9b378b2b1770364721471e4e8e7e1"),
                parse_scalar("0x275caca9fd14494fab9e3db29185b9f0a558a0ca7cdfef960946b32a30fb6db3"),
                parse_scalar("0x0c293f08fe34ad54c395ca48d81e0703d73e1ad8d7b8034201befe6eb8c4ecce"),
            ]
        );
        assert_eq!(
            hash_t4_x7_0(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            parse_scalar("0x0a2e0b6410af19d7b4e4faea251e2802b0a9b378b2b1770364721471e4e8e7e1")
        );
    }

    #[test]
    fn test_hash_t4_x7_5() {
        assert_eq!(
            hash_t4_x7(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            [
                parse_scalar("0x0955b93bc48c3e3f7f28e4d33a4ff74ae7ae393f087b60c07b6ccabb9ddd8dbe"),
                parse_scalar("0x239ffbbe176b8f6097f6e7860be5c4b4532ead1d5b05bc2347470ad765b6106f"),
                parse_scalar("0x02e5d5701b0b5d194d1cf6281f733ed438711f4e3007b8b53ebb4d8df1ec9858"),
            ]
        );
        assert_eq!(
            hash_t4_x7_0(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            parse_scalar("0x0955b93bc48c3e3f7f28e4d33a4ff74ae7ae393f087b60c07b6ccabb9ddd8dbe")
        );
    }

    #[test]
    fn test_hash_t5_x7_1() {
        assert_eq!(
            hash_t5_x7(DST, [from_const(42)]),
            [
                parse_scalar("0x1932043a791de9b3046b896ddcb2b322f8a3b536e81ef74832bb8c1c647e9ac6"),
                parse_scalar("0x16339d0e31dd7c3a288ed56db274eb910e70b420697a48bb287875b50e0b1500"),
                parse_scalar("0x25a1fe143804f3083ef417de3e0a19a4d492f4cbbc7e3cdd6b06eabdd6b29255"),
                parse_scalar("0x0fc2789a82124b040fe991604a2589eae85294cfa8d7280b93204985317e2dc6"),
            ]
        );
        assert_eq!(
            hash_t5_x7_0(DST, [from_const(42)]),
            parse_scalar("0x1932043a791de9b3046b896ddcb2b322f8a3b536e81ef74832bb8c1c647e9ac6")
        );
        assert_eq!(
            hash_t5_x7(from_const(42), [from_const(42)]),
            [
                parse_scalar("0x19bb9f8ebd865987b445b95c310e34b99d5302d589e0e45989ab066150a33cb2"),
                parse_scalar("0x0ca6f328442989cdf71fb66a60462dfb69b3cf7cfa1162ab371b272af3537e0d"),
                parse_scalar("0x17da5b7673b476da8b3230fdc2d9846109c0abe7ad0e6a6b3c268d1018a5e8ca"),
                parse_scalar("0x12d8f66880bf2f6424759a66e106a4fe18ef340269dbe40a8159d8e3d33b8dd7"),
            ]
        );
        assert_eq!(
            hash_t5_x7_0(from_const(42), [from_const(42)]),
            parse_scalar("0x19bb9f8ebd865987b445b95c310e34b99d5302d589e0e45989ab066150a33cb2")
        );
    }

    #[test]
    fn test_hash_t5_x7_2() {
        assert_eq!(
            hash_t5_x7(DST, [from_const(1), from_const(2)]),
            [
                parse_scalar("0x1a735b77f8fdf82d545fb49ef33cb59eeceb41ffc9e4805db4e44dac1a03b805"),
                parse_scalar("0x13f7b597e86f24bde11af6d7e1d1e82bb170818c62fdd4185e90e72ed0f99c9b"),
                parse_scalar("0x0b1aada72737e76cbc0d71ff407de52ce9118cff9b6ad8e063036fefa2df7c2c"),
                parse_scalar("0x1a7e693824c9d1376e53656383de1a9e74c7987b60dd315cc6b7b41e0f614b14"),
            ]
        );
        assert_eq!(
            hash_t5_x7_0(DST, [from_const(1), from_const(2)]),
            parse_scalar("0x1a735b77f8fdf82d545fb49ef33cb59eeceb41ffc9e4805db4e44dac1a03b805")
        );
    }

    #[test]
    fn test_hash_t5_x7_3() {
        assert_eq!(
            hash_t5_x7(DST, [from_const(3), from_const(4), from_const(5)]),
            [
                parse_scalar("0x274c01cbe43863cf151685b51117747080c3b223ed3846be638be3d90ce7e099"),
                parse_scalar("0x0b486b1b462f708ed054fe1fea593ddd0f460da6b49c15b10a620fb45094dfad"),
                parse_scalar("0x0caf1bcc8bcd98af11bf6270cacdeb42d8734e3dd26dd5cad7a43a5998f4c416"),
                parse_scalar("0x1bc3bf152183b049ba053c6badce677784df594f5fe94ed6ddf98c42ae81e1aa"),
            ]
        );
        assert_eq!(
            hash_t5_x7_0(DST, [from_const(3), from_const(4), from_const(5)]),
            parse_scalar("0x274c01cbe43863cf151685b51117747080c3b223ed3846be638be3d90ce7e099")
        );
    }

    #[test]
    fn test_hash_t5_x7_4() {
        assert_eq!(
            hash_t5_x7(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            [
                parse_scalar("0x2524eb8f645cd2411aad25d97ca693960bc85a20056a6bf27a6412deafecc4b5"),
                parse_scalar("0x2858a722085c3019028c4a645b1778fcce47510d8c8b5d7453a2d3071e434d4f"),
                parse_scalar("0x163ab9923addc5eaf0cf6f1a0db866f139a8d13e174b193d3b1892d278a29519"),
                parse_scalar("0x26a41b868a58ace4a29b2a78b8ed2ed9f7b1aa1a0be32b7104448248fc747ddb"),
            ]
        );
        assert_eq!(
            hash_t5_x7_0(
                DST,
                [from_const(6), from_const(7), from_const(8), from_const(9)]
            ),
            parse_scalar("0x2524eb8f645cd2411aad25d97ca693960bc85a20056a6bf27a6412deafecc4b5")
        );
    }

    #[test]
    fn test_hash_t5_x7_5() {
        assert_eq!(
            hash_t5_x7(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            [
                parse_scalar("0x13a21b0747d3f7e54873c8ed440f8c1f590c4771d394d249653965476111c3d0"),
                parse_scalar("0x1e297f3563719e44f479070a4791be6b425d004cd992d07a2b3d5ad8302156d5"),
                parse_scalar("0x281619904f28b4c82e2dc62d11155d6772907df75ed9efb321671aa808a2be0b"),
                parse_scalar("0x1535f13da639305b4224b7943be31dc2bf34a0783028d326a46511ebb3ef4b8d"),
            ]
        );
        assert_eq!(
            hash_t5_x7_0(
                DST,
                [
                    from_const(10),
                    from_const(11),
                    from_const(12),
                    from_const(13),
                    from_const(14),
                ]
            ),
            parse_scalar("0x13a21b0747d3f7e54873c8ed440f8c1f590c4771d394d249653965476111c3d0")
        );
    }
}
