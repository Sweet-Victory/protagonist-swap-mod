//! Body component IDs from Save Garage's native and generated NPC looks at
//! 8f4a7f3c96e5f958f61621b8471b07e8d2c0a1f6 (engine/charlooksdata.py and
//! engine/charlooksnpc.py). Model names are matched to the menu roster.
//! Only rows with one unambiguous head and both upper and lower body kits are listed.

type Piece = (u32, u32);
type BodyKits = (u64, u32, &'static [u32], &'static [u32]);

/// Sorted by model key. Each row gives the head, upper-body kits and lower-body kits.
#[rustfmt::skip]
const NPC_BODY_KITS: &[BodyKits] = &[
    (0x0067_870d_2444_5e05, 0xb295_cef9, &[0x9d4b_2c81], &[0x6a18_f72f]), // royce
    (0x014a_ef14_8363_5512, 0xa578_8fe7, &[0xfd44_db9a], &[0x49be_c1e7]), // luis
    (0x01ff_96cd_daa6_b347, 0x6970_168b, &[0x7333_67a8], &[0x53a7_5c53]), // chart_bachelor
    (0x0216_77e2_9560_6662, 0xca89_d29c, &[0x2bf6_5238], &[0x2199_dbd1]), // randy_kozlov
    (0x0273_b686_1bee_4f7b, 0xaffe_2bd3, &[0x2bf6_5238], &[0x2199_dbd1]), // chester
    (0x02df_496e_0482_eb58, 0x652f_0c9b, &[0xbc71_7a02], &[0xa113_7023]), // lori
    (0x0453_1ad4_b3db_3b07, 0xc30e_abcc, &[0x6675_a3a8], &[0x06be_d6f8]), // alicia
    (0x045a_c109_d956_7a91, 0x1e65_bc1a, &[0x7333_67a8], &[0x53a7_5c53]), // zach
    (0x0520_920f_df95_1443, 0x40cd_21b1, &[0x0212_08c8], &[0x74b2_ebcc]), // raul
    (0x05e3_4e14_2a69_ab81, 0x1beb_057a, &[0x6bfc_cada], &[0xc148_fef2]), // mendez
    (0x0684_90b0_dff2_cd9c, 0x89b0_ac16, &[0x806b_7d17], &[0x2d33_8191]), // petra_navarro
    (0x078c_c801_9e6f_59cc, 0x2d8b_359a, &[0xbd30_1170], &[0x5666_82c8]), // gabriel
    (0x07f3_03f5_6853_e280, 0x3403_b3bb, &[0xec2e_fb45], &[0x1b56_a917]), // dylan_mac
    (0x0870_a89d_fbaa_8de1, 0x8ad3_2a86, &[0xc689_737e], &[0xf31d_3444]), // annabelle
    (0x08e0_a12e_ad79_ff7f, 0x693a_dc76, &[0x2bf6_5238], &[0x2199_dbd1]), // nolan_crockett
    (0x0a23_1e3c_f60f_ec44, 0xacc5_6d44, &[0xec2e_fb45], &[0x1b56_a917]), // marco
    (0x0a68_95fe_9887_e668, 0x4be4_6571, &[0x3cc9_d6e0], &[0xc1ad_5152]), // frankie_delight
    (0x0c11_c6fb_a9c2_772e, 0x38bd_05c9, &[0x6219_b6a2], &[0xd2d3_1d4a]), // cryptonut
    (0x0c84_aba1_da98_953e, 0x6630_3289, &[0x806b_7d17], &[0x2d33_8191]), // rosebud
    (0x0f44_9c92_0c32_c876, 0xae75_d3a9, &[0x2e98_3408], &[0x26ed_03a6]), // evelyn_andrews
    (0x0f5d_0647_38f8_c03e, 0xdfb0_ea5d, &[0xbd30_1170], &[0x5666_82c8]), // dumpster
    (0x0fd3_5875_f1e1_407e, 0xb895_c0e2, &[0x7333_67a8], &[0x53a7_5c53]), // floyd_martin
    (0x1099_8cca_d8ec_aa4c, 0xdb6a_019a, &[0x4527_0712], &[0x0250_6232]), // yolanda
    (0x1132_1b77_96de_d18d, 0x64c7_5da6, &[0xec2e_fb45], &[0x1b56_a917]), // cordite_brown
    (0x1210_d94b_bfef_7b56, 0x91ae_8ff7, &[0xbd30_1170], &[0x5666_82c8]), // diego_lamora
    (0x1360_ae27_7e10_5942, 0x170f_2941, &[0x8c35_2341], &[0x6326_fdcb]), // hitman
    (0x138d_0fad_85de_3de1, 0xbc93_2e98, &[0x6675_a3a8], &[0x06be_d6f8]), // selina
    (0x1624_e1a9_6e07_bb8e, 0xe0d4_ee55, &[0x18cf_22e3], &[0x316c_c30d]), // maleek_rivers
    (0x1658_efe0_4ffb_ad08, 0x853b_69ce, &[0x7333_67a8], &[0x53a7_5c53]), // delights_bartender
    (0x16b8_c334_02f3_ddc5, 0x81f3_660a, &[0xd147_8b4f], &[0x88eb_74e6]), // maryam_ansari
    (0x16ef_8d8f_bb7f_364e, 0x9422_fb2b, &[0xbd30_1170], &[0x5666_82c8]), // dealergoon_joe
    (0x1766_0b20_7fce_35ba, 0x40f0_0266, &[0x7333_67a8, 0x8c35_2341], &[0x53a7_5c53, 0x6326_fdcb]), // hollow_earther
    (0x18cf_e8de_eb84_6f47, 0x0e04_dd8d, &[0xf177_fc87], &[0x0182_b7aa]), // viper
    (0x1a27_d838_33e2_3b98, 0x76c3_6d09, &[0x098b_b855], &[0xcd13_a1a6]), // cellerica_lauren
    (0x1ac3_3233_2a7e_7c3f, 0xac97_5a48, &[0x18cf_22e3], &[0x316c_c30d]), // boobie
    (0x1b40_cbe9_b70a_631b, 0x1fb9_2c4e, &[0x8669_b4b1], &[0xb54c_5b99]), // jerry_turner
    (0x1ea2_32f9_40b6_ca08, 0x27be_7266, &[0x4aa8_6d70], &[0x952f_57c7]), // donatello_assistant
    (0x1f43_afcf_42af_58b2, 0x029f_2310, &[0x3cd5_4088, 0xbd30_1170], &[0x0eaf_ad52, 0x5666_82c8]), // burim
    (0x21e1_b093_672c_b59c, 0x4d67_3a3d, &[0xbd30_1170], &[0x5666_82c8]), // felixtheten
    (0x229f_c8ca_df67_2d36, 0x3f67_8a7c, &[0x11db_dfbf], &[0xb812_545a]), // pool_shark
    (0x22ec_8605_0bbf_5e5d, 0xd417_d5ed, &[0x3cd5_4088], &[0x0eaf_ad52]), // mike_jimenez
    (0x23a7_8326_8391_4ddc, 0x388f_2e62, &[0x7ffd_5c92], &[0x115c_9349]), // dj_pretzel
    (0x2a48_446c_69f9_d5fa, 0xbb24_f2d5, &[0x11db_dfbf], &[0xb812_545a]), // naked_john
    (0x2b08_683b_1676_08fb, 0x9628_f5ad, &[0xc689_737e], &[0xf31d_3444]), // iris
    (0x2b0c_04be_04a7_8598, 0xd7a0_72a4, &[0x8c35_2341], &[0x6326_fdcb]), // dodo_steve
    (0x2b7c_732f_aac1_d224, 0x9b3d_442b, &[0x77cb_8151], &[0xb471_ebf7]), // bert
    (0x2beb_cc7a_03e6_177a, 0x24b6_9b4e, &[0xbd30_1170], &[0x5666_82c8]), // construction_boss
    (0x2d01_873c_887f_0976, 0x7283_cce7, &[0x4a59_7a36], &[0xab91_7c53]), // nicole
    (0x2e4f_667a_9d1b_7dfa, 0xd0b9_8dbc, &[0x8c35_2341], &[0x6326_fdcb]), // jackson_strap
    (0x2fe6_4dea_52dc_13eb, 0xc776_328b, &[0xa657_7e3d], &[0x0855_75a3]), // cecilia_richardson
    (0x3009_0882_2906_a50c, 0x8711_76a3, &[0xa657_7e3d], &[0x0855_75a3]), // courtney
    (0x30f6_02cd_4a50_2db8, 0x12dc_12dd, &[0x2e98_3408], &[0x26ed_03a6]), // scarlet_sun
    (0x3197_48de_90ce_237c, 0x798c_e1ae, &[0xbd30_1170], &[0x5666_82c8]), // mario_the_dancer
    (0x326c_6b5f_fbc2_42a2, 0xf29d_e3ac, &[0x18cf_22e3], &[0x316c_c30d]), // cass
    (0x3294_430c_a07d_09df, 0xf1a9_83b1, &[0xcb04_7daf], &[0xd8d2_4eca]), // dorean
    (0x3417_1362_b670_a572, 0x392a_c465, &[0x4aa8_6d70], &[0x952f_57c7]), // justin_tipman
    (0x3476_b4c6_3ccb_bcfd, 0x805f_f247, &[0xd164_02d4], &[0x19c2_5032]), // jordan
    (0x34e7_08a2_3009_ddb6, 0xdbe2_15df, &[0x806b_7d17], &[0x2d33_8191]), // bailey
    (0x3540_f074_4e04_d1e1, 0x9e41_1273, &[0x18cf_22e3], &[0x316c_c30d]), // jeremy
    (0x3587_6c80_fdfd_1d3b, 0x7367_2eca, &[0x77cb_8151], &[0xb471_ebf7]), // jimmy_speargunguy
    (0x3746_f6d0_a9f1_51e2, 0x745b_349f, &[0x4aa8_6d70], &[0x952f_57c7]), // sandy
    (0x3a0c_8caa_6d5f_5243, 0xec7d_c248, &[0xbd30_1170], &[0x5666_82c8]), // facetat
    (0x3c88_73a0_accd_ab46, 0x793f_225c, &[0x7333_67a8], &[0x53a7_5c53]), // jimmy_de_santa
    (0x3e0f_b176_76e5_6192, 0xdb9f_ed5f, &[0x2bf6_5238], &[0x2199_dbd1]), // artim
    (0x3e7b_2bd3_47f8_ebc5, 0x5d19_0386, &[0xc689_737e], &[0xf31d_3444]), // mommy
    (0x40be_76d2_b392_2bdb, 0x73dd_d848, &[0x2bf6_5238], &[0x2199_dbd1]), // bledar
    (0x40e0_e49a_387f_cabb, 0x7df6_3545, &[0xd164_02d4], &[0x19c2_5032]), // jacki
    (0x4167_89c6_87bf_c390, 0x36a4_0de7, &[0xec2e_fb45], &[0x1b56_a917]), // ricky_miller
    (0x4319_2bcc_fbd9_3d93, 0x1f06_a786, &[0xbc71_7a02], &[0xa113_7023]), // farmer_wendy
    (0x4568_0105_01d9_60a9, 0x87dc_48e7, &[0xd908_929b], &[0x32b4_fa79]), // terro
    (0x4578_6d24_edab_10d3, 0x87d1_2363, &[0x6bfc_cada], &[0xc148_fef2]), // y_valet_svr
    (0x473b_27cb_8914_44ac, 0x2adf_de0e, &[0xbd30_1170], &[0x5666_82c8]), // yasmani_cabrera
    (0x4a7d_c1c2_2168_6fa7, 0x93d2_aee3, &[0x77cb_8151], &[0xb471_ebf7]), // delights_dj
    (0x4b5b_3483_dc51_9808, 0x443d_b09c, &[0x8669_b4b1], &[0xb54c_5b99]), // tal_kb
    (0x4b71_4180_5efb_05e7, 0x3729_43f0, &[0xf552_f633], &[0x54b2_3226]), // jaylah
    (0x4c70_5a0a_b29a_91ff, 0xfabf_eae7, &[0x8c35_2341], &[0x6326_fdcb]), // tal_bu
    (0x4cb4_5e27_5795_d02a, 0xdce5_04aa, &[0xf552_f633], &[0x54b2_3226]), // liz_jackson
    (0x4cbc_efed_00b8_e852, 0xd97c_e19e, &[0x8c35_2341], &[0x6326_fdcb]), // beau_carson
    (0x4fe4_325a_8e0e_e0a4, 0xedfb_d8fa, &[0xbd30_1170], &[0x5666_82c8]), // elonzo
    (0x514a_c8cd_0e5a_255b, 0x4bb5_5423, &[0xcc63_85ee], &[0x8ab7_c48b]), // marv_carpenter
    (0x5220_07f2_e2d2_e61d, 0xb780_163a, &[0x0001_dc74], &[0xd1f6_9b2d]), // jess
    (0x55d9_7bb8_3a6a_9710, 0xe2d2_cf62, &[0x6675_a3a8], &[0x06be_d6f8]), // marta_ruiz
    (0x5678_8e20_5efa_6c5b, 0xc80c_0178, &[0xba0b_fa29], &[0x3737_c189]), // enrique_romero
    (0x5759_7238_34db_9660, 0x4ff3_36e8, &[0x806b_7d17], &[0x2d33_8191]), // isabella
    (0x5780_abbe_b254_2bd8, 0x6d0d_3188, &[0x3cd5_4088], &[0x0eaf_ad52]), // tal_dj_bd
    (0x584e_aea2_d799_d824, 0x3a0a_5640, &[0x8669_b4b1], &[0xb54c_5b99]), // runthagauntlet
    (0x5c2b_66c1_bc28_4e40, 0x23b0_5efa, &[0x18cf_22e3], &[0x316c_c30d]), // bar_aviator2
    (0x5c5d_8564_9d68_d72e, 0x8450_d524, &[0x7333_67a8], &[0x53a7_5c53]), // roman_olson
    (0x5cd5_5589_d742_7c79, 0xb523_1bf7, &[0x806b_7d17, 0xa657_7e3d], &[0x0855_75a3, 0x2d33_8191]), // swamp_witch
    (0x5d04_0bc4_a4cf_ce56, 0xd945_b6ec, &[0xa657_7e3d], &[0x0855_75a3]), // sam_billysgang
    (0x5d4c_c92c_ff53_0693, 0x1ea8_dd3c, &[0x8c35_2341], &[0x6326_fdcb]), // tub_drummer
    (0x5d69_5ad7_fa3b_d255, 0x18ea_c247, &[0x18cf_22e3], &[0x316c_c30d]), // lavaughn
    (0x5e8e_3f07_b896_5f5a, 0x7a07_e4d5, &[0x098b_b855], &[0xcd13_a1a6]), // cellerica_cassie
    (0x607d_06da_3e30_8a2c, 0x5e77_603c, &[0xd164_02d4], &[0x19c2_5032]), // roxy
    (0x60c2_ed33_168c_a0ab, 0xe4bd_82d4, &[0x806b_7d17], &[0x2d33_8191]), // pricilla_pace
    (0x6205_2ce2_a2e0_8b1c, 0xbbff_7edd, &[0x2bf6_5238], &[0x2199_dbd1]), // tyrone_russo
    (0x6231_8d82_e988_9b89, 0xd352_8f51, &[0xfd44_db9a], &[0x49be_c1e7]), // skinny
    (0x62c9_fb89_039f_1429, 0x5c19_8143, &[0xec2e_fb45], &[0x1b56_a917]), // lucia_dad
    (0x6307_3d1e_e4a0_783a, 0xe76e_e9cc, &[0x0e90_6361], &[0x322b_75c7]), // vicki
    (0x643c_be8a_dddc_9c02, 0x9a25_5a54, &[0xc3a6_43c5], &[0xcad0_79d6]), // percy
    (0x67bd_b9cc_6a2f_38bd, 0x5148_1f61, &[0x3cd5_4088], &[0x0eaf_ad52]), // lucky_the_dancer
    (0x68eb_4cbe_3033_b00f, 0xeba6_957e, &[0x2bf6_5238], &[0x2199_dbd1]), // theimmigrator
    (0x693d_0f61_2e97_a026, 0xefb7_c88c, &[0x3cd5_4088], &[0x0eaf_ad52]), // theo
    (0x6a56_2fc9_f367_4628, 0xb547_ed5a, &[0xcecb_7e21], &[0x0576_1ffc]), // jose_bermudez
    (0x6a5a_1e6a_82d9_b48c, 0x711c_e662, &[0x806b_7d17], &[0x2d33_8191]), // briana
    (0x6b95_99b1_bfd2_5c45, 0xfe63_3659, &[0x77cb_8151], &[0xb471_ebf7]), // sam_the_bookie
    (0x6c08_84da_f00c_83f0, 0x4d30_e9d3, &[0x18cf_22e3], &[0x316c_c30d]), // tal_dj_sj
    (0x6d38_ac5f_a336_cdda, 0x54d6_5e8d, &[0xbc71_7a02], &[0xa113_7023]), // cal_sister
    (0x6e4e_ef2f_33f4_1eeb, 0x6e9f_54e3, &[0x0001_dc74], &[0xd1f6_9b2d]), // party_exassist
    (0x6fbc_d378_1c5f_d4d0, 0xb30c_3a39, &[0xbd30_1170], &[0x5666_82c8]), // manuel
    (0x709e_a845_fc7b_481c, 0x2c5f_6442, &[0xc689_737e], &[0xf31d_3444]), // hammerlady
    (0x73da_f695_4737_f08f, 0x96e7_41dc, &[0xec2e_fb45], &[0x1b56_a917]), // kd
    (0x7412_52ef_7531_1613, 0x312e_98b0, &[0x9290_502f], &[0x1e03_5c9a]), // hotel_playboy
    (0x7450_1e28_7a8c_33da, 0xaf93_4126, &[0xa657_7e3d], &[0x0855_75a3]), // marissa_tercio
    (0x74dc_65cf_c258_be43, 0x99eb_6fd5, &[0xbd30_1170], &[0x5666_82c8]), // florencio
    (0x7659_6606_902d_a9b0, 0x7454_0347, &[0x77cb_8151], &[0xb471_ebf7]), // wyman
    (0x76c9_1ba0_f537_9a32, 0x9c52_f35f, &[0x8669_b4b1], &[0xb54c_5b99]), // moses_watkins
    (0x76ea_8fae_9274_d7cb, 0xef27_521a, &[0x4775_6642], &[0x31a2_cfa7]), // emelda
    (0x78b2_0460_5ba1_3d15, 0x7777_b1b0, &[0x2bf6_5238], &[0x2199_dbd1]), // little_sal
    (0x78b2_6fde_4636_0cd8, 0x83bc_fe34, &[0x7333_67a8], &[0x53a7_5c53]), // cal
    (0x78b5_0373_8907_ce36, 0xcf0b_b7ed, &[0x77cb_8151], &[0xb471_ebf7]), // aussie
    (0x7993_f6d0_7473_025a, 0x33c2_847e, &[0x3cd5_4088], &[0x0eaf_ad52]), // hector_bookie
    (0x79e5_a547_7516_f1e9, 0x78a1_0cbb, &[0xd164_02d4], &[0x19c2_5032]), // monalisa
    (0x7bec_e054_2858_499b, 0xf418_1c4f, &[0x18cf_22e3], &[0x316c_c30d]), // drequan
    (0x7d47_5b71_31a0_25b2, 0x0f52_4100, &[0xd164_02d4], &[0x19c2_5032]), // cerise
    (0x7d5c_1964_d94f_2d9d, 0xcfc0_8679, &[0x3cd5_4088], &[0x0eaf_ad52]), // abe_gonzales
    (0x7eac_36de_be2a_9a58, 0x979b_619b, &[0x2bf6_5238], &[0x2199_dbd1]), // savon
    (0x7f84_2b00_70d1_575e, 0x98f9_1378, &[0x806b_7d17], &[0x2d33_8191]), // cellerica_jenna
    (0x7fc4_f554_eaf5_6172, 0x6ee2_6d93, &[0xbd30_1170], &[0x5666_82c8]), // danny
    (0x7fce_5acd_0ea9_27b3, 0x507d_99b2, &[0xec2e_fb45], &[0x1b56_a917]), // kamal
    (0x802a_4242_f589_99e5, 0x92ad_f3c5, &[0x18cf_22e3], &[0x316c_c30d]), // raymond
    (0x8137_9303_f4ec_add1, 0x0e2d_989a, &[0x480e_73df], &[0x9695_6faa]), // omar_dawoud
    (0x81d0_6b37_b968_21f6, 0x461a_d456, &[0x8c35_2341], &[0x6326_fdcb]), // catfish
    (0x82c9_b129_7f82_b78f, 0x41e5_7eb5, &[0x2bf6_5238], &[0x2199_dbd1]), // alex
    (0x833a_37c2_8af1_c140, 0x1613_6c79, &[0xa657_7e3d], &[0x0855_75a3]), // nancy_buchanan
    (0x8382_622e_1338_4057, 0x7c74_8983, &[0x5c98_71da], &[0x19cc_4248]), // zaria_luckett
    (0x83b2_f7d6_6155_d398, 0xe9b2_191d, &[0xd164_02d4], &[0x19c2_5032]), // baelux
    (0x83f6_7ab7_9345_8094, 0xd656_7005, &[0x2bf6_5238, 0x47ca_faad], &[0x2199_dbd1, 0xd865_f7f2]), // donnie
    (0x8448_4aad_b4cd_7370, 0x7dc5_8124, &[0xa657_7e3d], &[0x0855_75a3]), // erin_henshaw
    (0x852e_7064_e03c_2d7f, 0x0e3c_e7d0, &[0xc689_737e], &[0xf31d_3444]), // cellerica_megan
    (0x862a_1f6f_a339_96df, 0xc39c_3ae4, &[0x4aa8_6d70], &[0x952f_57c7]), // phil_jr
    (0x866a_f8fd_d10e_b866, 0xd7bb_d08b, &[0x7333_67a8], &[0x53a7_5c53]), // sweat_juicy
    (0x86a6_f855_9532_c11b, 0x9a7d_f1d8, &[0xcb04_7daf], &[0xd8d2_4eca]), // rita
    (0x8845_ac59_a566_97fa, 0x7591_e5fa, &[0x806b_7d17], &[0x2d33_8191]), // rosella_gallo
    (0x89a8_12a4_b73a_f802, 0x7d5f_3924, &[0xba0b_fa29], &[0x3737_c189]), // gustavo_herrera
    (0x89a8_c70f_dd15_86b4, 0xeb65_fc72, &[0x7333_67a8], &[0x53a7_5c53]), // dr_bill
    (0x8a7a_70e9_6c6f_56a8, 0x8898_9292, &[0x6219_b6a2, 0xbd30_1170], &[0x5666_82c8, 0xd2d3_1d4a]), // andres_deleon
    (0x8af7_967d_74b6_ec24, 0x9cee_6be8, &[0x2bf6_5238], &[0x2199_dbd1]), // fabien_larouche
    (0x8b25_fb11_bca9_0835, 0x84b8_da77, &[0xd164_02d4], &[0x19c2_5032]), // stefanie
    (0x8c34_90cc_b950_faaf, 0x9d89_f376, &[0xaa4c_0a3f], &[0x983e_f93c]), // rocky_chavez
    (0x8d3c_0132_02ae_605d, 0x898a_848b, &[0x8669_b4b1], &[0xb54c_5b99]), // dr_ray_dangelo
    (0x8d5d_af70_f32c_ac46, 0x6113_cbf7, &[0x2bf6_5238], &[0x2199_dbd1]), // erjon
    (0x8d60_4270_5e8a_dd98, 0x0475_890f, &[0x2bf6_5238], &[0x2199_dbd1]), // fabi
    (0x8d8e_ad86_5b4f_77ad, 0xd496_3703, &[0x77cb_8151], &[0xb471_ebf7]), // jeff
    (0x8e62_d235_5b08_25dd, 0x23ef_869f, &[0xcb04_7daf], &[0xd8d2_4eca]), // rhonda
    (0x8f22_9052_dc69_56c0, 0xdbc3_b8b0, &[0x4aa8_6d70], &[0x952f_57c7]), // santino
    (0x9011_e026_190e_714d, 0x4149_6acf, &[0x7333_67a8], &[0x53a7_5c53]), // hank
    (0x90c2_e567_5897_ee6a, 0xc86c_74a7, &[0x57df_ac1f], &[0xeba0_1e6e]), // joe_lannuzzi
    (0x91c0_22b6_a00a_af95, 0xa9b6_6488, &[0x3cd5_4088], &[0x0eaf_ad52]), // wax
    (0x9227_9ad0_cdcf_18f0, 0x2c06_5793, &[0x4aa8_6d70], &[0x952f_57c7]), // chart_bestman
    (0x925d_0fe9_54ab_f111, 0xdfff_4e92, &[0x6675_a3a8], &[0x06be_d6f8]), // janice
    (0x932f_1943_f1af_2247, 0x3da2_ff2d, &[0x2bf6_5238], &[0x2199_dbd1]), // pisswasser_nein
    (0x9395_3b7a_0799_9c07, 0xd23f_954d, &[0x18cf_22e3], &[0x316c_c30d]), // bush
    (0x93c2_cf38_3849_8dd7, 0xcc0b_a891, &[0x806b_7d17], &[0x2d33_8191]), // valentina
    (0x9546_0bfd_b390_7738, 0xda41_b1ae, &[0x806b_7d17], &[0x2d33_8191]), // mandy
    (0x96d3_ea1d_9b86_6484, 0xd026_2cd8, &[0x11db_dfbf], &[0xb812_545a]), // kenny_brewster
    (0x96d9_2d9f_2d39_d637, 0xd181_e0bb, &[0x7333_67a8], &[0x53a7_5c53]), // delights_bouncer
    (0x9778_d525_1724_f0bc, 0xd93c_091b, &[0x2bf6_5238], &[0x2199_dbd1]), // dunk
    (0x9791_40b5_4d3c_357b, 0xecae_4d3d, &[0x11db_dfbf], &[0xb812_545a]), // chester_fuller
    (0x97eb_860b_08d7_bfb4, 0x185e_9bfc, &[0x2bf6_5238], &[0x2199_dbd1]), // lance_the_dancer
    (0x9848_b1fd_d0fe_7391, 0xbe8f_546a, &[0x4aa8_6d70], &[0x952f_57c7]), // cameron
    (0x9a81_fc51_9733_4865, 0x149f_f71c, &[0xbd30_1170], &[0x5666_82c8]), // benicio_banda
    (0x9c18_ac37_38b4_1760, 0xb4e5_108c, &[0x4aa8_6d70], &[0x952f_57c7]), // cal_brother_in_law
    (0x9cba_6e69_c550_0518, 0x7566_844b, &[0xbd30_1170], &[0x5666_82c8]), // beelzebub
    (0x9d23_a0d3_048b_6bde, 0x572c_87dd, &[0xc842_ddd5], &[0xb50c_ef8a]), // statewide_attorney
    (0x9e28_4887_cdd9_4a13, 0x4f6d_ece4, &[0xec2e_fb45], &[0x1b56_a917]), // marcel
    (0x9e6e_a7cb_5629_a1d7, 0x8dc9_31bb, &[0x4845_169d], &[0x692a_a56e]), // brian_bradley
    (0x9f1e_a99d_7003_7edb, 0xfb7f_05c4, &[0x41d0_8dc6], &[0x6834_c5ba]), // dealergoon_milton
    (0x9fc8_a039_8122_a316, 0x0c0e_b8c4, &[0x2bf6_5238], &[0x2199_dbd1]), // donatello_lambrini
    (0xa104_9361_f5e5_884c, 0xcc20_0a1a, &[0x2bf6_5238], &[0x2199_dbd1]), // beefslap
    (0xa1cb_1f3b_6345_36da, 0xc8f3_1643, &[0x6675_a3a8], &[0x06be_d6f8]), // vanessa
    (0xa1e0_ca17_9609_4e61, 0x7610_ef46, &[0xcb04_7daf], &[0xd8d2_4eca]), // firewitch
    (0xa27c_3730_945b_0c1c, 0x7a95_3c7e, &[0x7555_5c96], &[0x3ad5_98a9]), // kenton_rees
    (0xa35f_a194_c4f0_eb23, 0x5510_c9db, &[0x8669_b4b1], &[0xb54c_5b99]), // dj_sj_manager
    (0xa374_7638_cb2d_b98b, 0xb5aa_2381, &[0xf460_61ae], &[0x7014_5642]), // vypertec
    (0xa4c5_6bec_8826_3a0f, 0xf0a3_96e8, &[0x4aa8_6d70], &[0x952f_57c7]), // wesley_simmons
    (0xa742_4d94_da17_ba53, 0x9869_3290, &[0xe4bf_afef], &[0x7e44_5d8c]), // levi
    (0xa742_d565_42b2_2aea, 0x59bb_c394, &[0x7333_67a8], &[0x53a7_5c53]), // bud
    (0xac32_2d97_811b_1901, 0x930e_7689, &[0x499d_a9b2], &[0x09a9_d095]), // mia
    (0xae4a_ccbf_8394_6854, 0x24e8_5ddc, &[0x6219_b6a2], &[0xd2d3_1d4a]), // castro
    (0xaec5_db22_dadb_208d, 0xb753_5635, &[0x4aa8_6d70], &[0x952f_57c7]), // douche
    (0xb1f3_7f6d_a0f3_b21d, 0x506a_e17d, &[0x77cb_8151], &[0xb471_ebf7]), // pilot_pete
    (0xb288_3d6f_ed95_68b5, 0x6662_ec94, &[0x77cb_8151], &[0xb471_ebf7]), // buddy_krever
    (0xb39a_6081_10a5_6c9d, 0x5aaa_6df3, &[0x7ffd_5c92], &[0x115c_9349]), // pete_galecki
    (0xb4f6_1252_4ed9_e2fb, 0xf654_86ab, &[0xd164_02d4], &[0x19c2_5032]), // tal_sr
    (0xb530_f1d8_bea1_bb96, 0xe027_c81d, &[0xbd30_1170], &[0x5666_82c8]), // felipe
    (0xb691_2a80_ed6c_91a8, 0x62b5_5301, &[0xab50_52f7], &[0x4f23_e598]), // brian
    (0xbb81_32d8_0f85_861b, 0xb427_eaad, &[0x8669_b4b1, 0xec2e_fb45], &[0x1b56_a917, 0xb54c_5b99]), // dj_tipdollaz
    (0xc0e7_588f_4ebe_c5f4, 0x15ac_4adc, &[0x57df_ac1f], &[0xeba0_1e6e]), // farmer_ronny
    (0xc109_b0fc_fa93_4ae2, 0xe1a7_25e3, &[0x806b_7d17], &[0x2d33_8191]), // kat
    (0xc171_9acf_7125_4022, 0x03bd_67df, &[0x8c35_2341], &[0x6326_fdcb]), // carter_abbott
    (0xc210_2a73_ea34_91b8, 0x4824_c846, &[0x4aa8_6d70], &[0x952f_57c7]), // cullen
    (0xc2bd_c943_30ba_6e27, 0x023b_0260, &[0xec2e_fb45], &[0x1b56_a917]), // dook
    (0xc4ea_666d_0ed2_4750, 0x7e03_e132, &[0xdedb_c979], &[0xff8e_3bfa]), // yvonne
    (0xc5d1_fa60_ff5a_277f, 0x3ef8_932a, &[0xa4b8_479a], &[0x0d0f_fbae]), // herbert_watson
    (0xc943_394e_4049_1572, 0xdfb9_d1f4, &[0x504d_0d6a], &[0x2c4e_aa09]), // chart_friend
    (0xc9aa_e113_15f5_9002, 0xcaaf_1d6d, &[0x504d_0d6a], &[0x2c4e_aa09]), // kevin_kueh
    (0xca39_e714_5c2e_c584, 0x743f_802b, &[0xbc71_7a02], &[0xa113_7023]), // hotelwoman
    (0xccc9_f72e_b8f1_7fbe, 0xade5_fde8, &[0x7ffd_5c92], &[0x115c_9349]), // sparky
    (0xcde8_de02_c10f_3125, 0xfb53_9426, &[0x2bf6_5238], &[0x2199_dbd1]), // bar_aviator4
    (0xce2c_08b1_3d84_309f, 0x31e2_d0c7, &[0x77cb_8151], &[0xb471_ebf7]), // parole_officer
    (0xd0bd_2689_fb60_cc6e, 0xefc7_84dd, &[0x6675_a3a8], &[0x06be_d6f8]), // cellerica_natalie
    (0xd1bd_d587_d901_b9c0, 0x746f_8724, &[0xbd30_1170], &[0x5666_82c8]), // emilio_rayos
    (0xd2be_373a_eca7_2031, 0x5a35_aa86, &[0x18cf_22e3], &[0x316c_c30d]), // dwnply
    (0xd326_3019_b60a_28d1, 0xff80_46b5, &[0x4aa8_6d70], &[0x952f_57c7]), // ej_billysgang
    (0xd373_0322_0d88_ba9f, 0xf8f1_78da, &[0x57df_ac1f], &[0xeba0_1e6e]), // alvan_west
    (0xd399_3191_eab0_1790, 0x94ca_f7b6, &[0x2bf6_5238], &[0x2199_dbd1]), // vinny_capsik
    (0xd688_3f21_19d3_cf93, 0xe8f3_995d, &[0x6219_b6a2], &[0xd2d3_1d4a]), // billy
    (0xd713_8b58_d997_bdb9, 0xc89d_73a8, &[0xcb04_7daf], &[0xd8d2_4eca]), // mam_matthews
    (0xd873_1427_ebea_e732, 0x2014_2892, &[0x6a54_ab80], &[0x6e4a_125f]), // hotel_widow
    (0xda23_469a_7cd6_714b, 0x2638_f118, &[0x098b_b855], &[0xcd13_a1a6]), // bailey_moore
    (0xda3d_607f_0cd5_5424, 0x76a7_ad2d, &[0x58c1_192a], &[0x6c6b_7602]), // linda
    (0xda41_2f9f_9201_73bc, 0xbce7_b97e, &[0x2bf6_5238], &[0x2199_dbd1]), // bret_vogel
    (0xda51_d9d7_6a9c_8cb1, 0x93f0_4161, &[0x6219_b6a2], &[0xd2d3_1d4a]), // dave
    (0xdb5b_5948_a15d_ecea, 0xdda4_ecbc, &[0xd164_02d4], &[0x19c2_5032]), // darianna
    (0xdc05_a04b_c981_f1f5, 0x22b9_3d07, &[0x07f3_1306], &[0x7011_7f90]), // pooch
    (0xdc81_117a_4231_93d2, 0xc98d_ae8b, &[0x8c35_2341], &[0x6326_fdcb]), // noah
    (0xdcd7_99a2_2742_14c5, 0xe098_cf83, &[0x2bf6_5238], &[0x2199_dbd1]), // bar_aviator1
    (0xe06f_4c6c_886b_aa9c, 0x24b8_81df, &[0x2bf6_5238], &[0x2199_dbd1]), // watchdealer
    (0xe0dc_02f7_0672_b1b0, 0x20a7_fe5f, &[0x806b_7d17], &[0x2d33_8191]), // debora
    (0xe344_f3e3_ede0_dc42, 0xcdb4_1065, &[0x4aa8_6d70], &[0x952f_57c7]), // mattia
    (0xe4c1_bf3f_1bc2_5ab6, 0x6970_ce12, &[0xba0b_fa29], &[0x3737_c189]), // frank
    (0xe4e6_c122_9de1_ff1f, 0x5725_767b, &[0xbc71_7a02], &[0xa113_7023]), // courtney_maypole
    (0xe51c_07d4_7574_e857, 0x1ad7_7bbf, &[0x5c98_71da], &[0x19cc_4248]), // ali
    (0xe587_1d63_e028_03c6, 0x51af_ebc3, &[0xcecb_7e21], &[0x0576_1ffc]), // cesar_navarro
    (0xe6cb_a91c_740f_aa34, 0x27dc_7ca8, &[0x4aa8_6d70], &[0x952f_57c7]), // bj
    (0xe7e0_14d4_8297_4e05, 0xc393_1492, &[0x4aa8_6d70], &[0x952f_57c7]), // anchor_bartender
    (0xe80f_ccc0_d913_ff5f, 0x00e9_3e8f, &[0x6675_a3a8], &[0x06be_d6f8]), // bianca_celestino
    (0xe964_8a99_e287_0f62, 0x9ab7_ebb0, &[0x6675_a3a8], &[0x06be_d6f8]), // andrea
    (0xe9de_1709_57de_53d4, 0x97ef_7dc3, &[0x7333_67a8], &[0x53a7_5c53]), // doug
    (0xea6f_af33_f6c8_2d0c, 0xc54d_178f, &[0xc3a6_43c5], &[0xcad0_79d6]), // benedict_halifax
    (0xeac9_ac77_6adc_479a, 0xe4ff_00df, &[0x4aa8_6d70], &[0x952f_57c7]), // president_russo
    (0xeb35_7e38_621b_8c2e, 0xa63b_0308, &[0x4dac_b222], &[0x1528_47e3]), // phil_cassidy
    (0xebc2_6226_a6ac_6c9e, 0x5a6e_0bef, &[0x6675_a3a8], &[0x06be_d6f8]), // camila_fuentes
    (0xed44_5a06_2884_53de, 0x2a2f_d372, &[0x77cb_8151], &[0xb471_ebf7]), // dr_merle
    (0xee5d_d294_d292_8521, 0x0ac0_53d7, &[0x6219_b6a2], &[0xd2d3_1d4a]), // hotel_bartender
    (0xef81_c48f_4bd4_0add, 0xe4f3_bc97, &[0x9bad_e3ef], &[0x3634_aca6]), // lexy_campbell
    (0xefcf_d42b_948e_15c3, 0x68ff_bc27, &[0x8669_b4b1, 0xec2e_fb45], &[0x1b56_a917, 0xb54c_5b99]), // liquid_wilson
    (0xf04e_30c8_6aed_4edb, 0xe54c_f99a, &[0x3cd5_4088], &[0x0eaf_ad52]), // karim
    (0xf137_511d_fd7b_98eb, 0x6422_29d0, &[0x8c35_2341], &[0x6326_fdcb]), // judd_beavan
    (0xf1e4_4164_9d94_0c24, 0xc6dc_eb08, &[0xbd30_1170], &[0x5666_82c8]), // manny_muscles
    (0xf21b_7db3_c98f_9a00, 0xbde9_6725, &[0x7ffd_5c92], &[0x115c_9349]), // rob_car_salesman
    (0xf2e1_4bd4_fceb_b54f, 0x66e4_bb62, &[0x4a59_7a36], &[0xab91_7c53]), // andy
    (0xf46e_b42f_183d_d48b, 0x9310_635d, &[0xcb04_7daf], &[0xd8d2_4eca]), // shirley_baker
    (0xf7ba_1474_2e80_440a, 0x06bf_c147, &[0x18cf_22e3], &[0x316c_c30d]), // boobie_driver
    (0xf80f_6f17_b225_274a, 0x5b51_d4fe, &[0x7333_67a8], &[0x53a7_5c53]), // shane
    (0xf912_fe88_a463_c443, 0x1c50_4bcc, &[0x7333_67a8], &[0x53a7_5c53]), // thiago
    (0xfa11_175e_a847_539d, 0x4298_1428, &[0x4aa8_6d70], &[0x952f_57c7]), // gil_reynolds
    (0xfa19_0cf1_8324_a6f2, 0x3c51_ae0d, &[0x499d_a9b2], &[0x09a9_d095]), // lorena_caminos
    (0xfc8b_0d7f_53e8_43cd, 0x90e6_2fb8, &[0x18cf_22e3], &[0x316c_c30d]), // roscoe
    (0xfc9a_0835_7559_795f, 0x1581_1dac, &[0x57df_ac1f], &[0xeba0_1e6e]), // giorgio_gallo
    (0xfcf7_7edd_7160_46eb, 0x1f77_f495, &[0x460f_9188], &[0xa081_6e1c]), // jalen_wang
    (0xfe7a_811a_27ea_69a5, 0xb20e_3958, &[0x4aa8_6d70], &[0x952f_57c7]), // wade_howard
    (0xff46_43a0_ddd8_fa46, 0x4779_bf7c, &[0x7555_5c96], &[0x3ad5_98a9]), // dante_fresh
    (0xff74_081f_cec5_d72f, 0x7964_0cb6, &[0x7333_67a8], &[0x53a7_5c53]), // arnold_rubio
    (0xffc7_a298_fa5e_0088, 0xc220_9da3, &[0xd164_02d4], &[0x19c2_5032]), // jada_watts
];

/// Checks that both outfits carry a known head and both body areas of the selected model.
/// Appearance variants are allowed to change.
pub(crate) fn shared_body(model: u64, preset: &[Piece], outfit: &[Piece]) -> bool {
    let Ok(index) = NPC_BODY_KITS.binary_search_by_key(&model, |row| row.0) else {
        return false;
    };
    let (_, head, upper, lower) = NPC_BODY_KITS[index];
    let shared = |kit| {
        preset.iter().any(|&(component, _)| component == kit)
            && outfit.iter().any(|&(component, _)| component == kit)
    };
    shared(head) && upper.iter().copied().any(shared) && lower.iter().copied().any(shared)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VICKI: u64 = 0x6307_3d1e_e4a0_783a;
    const VICKI_BODY: [Piece; 3] = [
        (0xe76e_e9cc, 0x44e2_1c90),
        (0x0e90_6361, 0x44e2_1c90),
        (0x322b_75c7, 0x44e2_1c90),
    ];

    #[test]
    fn keeps_body_with_changed_variants_and_cosmetics() {
        let preset = [VICKI_BODY[0], VICKI_BODY[1], VICKI_BODY[2], (1, 10), (2, 20)];
        let mut outfit = VICKI_BODY;
        outfit[1].1 = 0x7af3_da26;
        assert!(shared_body(VICKI, &preset, &outfit));
    }

    #[test]
    fn requires_complete_body_in_both_looks() {
        assert!(!shared_body(VICKI, &VICKI_BODY, &VICKI_BODY[..2]));
        assert!(!shared_body(VICKI, &VICKI_BODY[..2], &VICKI_BODY));
        assert!(!shared_body(0, &VICKI_BODY, &VICKI_BODY));
    }

    #[test]
    fn distinguishes_donors_that_share_skin_kits() {
        const MANDY: u64 = 0x9546_0bfd_b390_7738;
        let mandy = [(0xda41_b1ae, 0), (0x806b_7d17, 0), (0x2d33_8191, 0)];
        let isabella = [(0x4ff3_36e8, 0), (0x806b_7d17, 0), (0x2d33_8191, 0)];
        assert!(shared_body(MANDY, &mandy, &mandy));
        assert!(!shared_body(MANDY, &mandy, &isabella));
    }

    #[test]
    fn table_is_sorted_with_a_unique_head_per_donor() {
        use std::collections::HashSet;
        assert!(NPC_BODY_KITS.windows(2).all(|rows| rows[0].0 < rows[1].0));
        let mut heads = HashSet::new();
        assert!(NPC_BODY_KITS.iter().all(|(_, head, upper, lower)| {
            !upper.is_empty() && !lower.is_empty() && heads.insert(*head)
        }));
    }
}
