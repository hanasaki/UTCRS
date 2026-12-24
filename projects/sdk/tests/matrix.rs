// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use hanaden_utcrs::{model::*, reporting::report};
fn check(n: usize) {
    let mut root = Suite::new("release");
    let mut seen = vec![];
    let mut expected = [0; 4];
    for i in 0..6 {
        let k = (n / 4usize.pow(i)) % 4;
        expected[k] += 1;
        let id = format!("case{i}");
        let mut child = Suite::new(&format!("leaf{i}"));
        child.tests.push(Case::new(&id));
        root.suites.push(child);
        if k != 3 {
            seen.push(Observation::new(
                &id,
                [Status::Pass, Status::Fail, Status::Skip][k],
            ));
        }
    }
    let r = report(&root, &seen).unwrap();
    assert_eq!([r.passed, r.failed, r.skipped, r.missing.len()], expected);
    assert_eq!(r.ok, n == 0);
    assert_eq!(r.children.len(), 6);
}
#[test]
fn suite_0000() {
    check(0)
}
#[test]
fn suite_0001() {
    check(1)
}
#[test]
fn suite_0002() {
    check(2)
}
#[test]
fn suite_0003() {
    check(3)
}
#[test]
fn suite_0004() {
    check(4)
}
#[test]
fn suite_0005() {
    check(5)
}
#[test]
fn suite_0006() {
    check(6)
}
#[test]
fn suite_0007() {
    check(7)
}
#[test]
fn suite_0008() {
    check(8)
}
#[test]
fn suite_0009() {
    check(9)
}
#[test]
fn suite_0010() {
    check(10)
}
#[test]
fn suite_0011() {
    check(11)
}
#[test]
fn suite_0012() {
    check(12)
}
#[test]
fn suite_0013() {
    check(13)
}
#[test]
fn suite_0014() {
    check(14)
}
#[test]
fn suite_0015() {
    check(15)
}
#[test]
fn suite_0016() {
    check(16)
}
#[test]
fn suite_0017() {
    check(17)
}
#[test]
fn suite_0018() {
    check(18)
}
#[test]
fn suite_0019() {
    check(19)
}
#[test]
fn suite_0020() {
    check(20)
}
#[test]
fn suite_0021() {
    check(21)
}
#[test]
fn suite_0022() {
    check(22)
}
#[test]
fn suite_0023() {
    check(23)
}
#[test]
fn suite_0024() {
    check(24)
}
#[test]
fn suite_0025() {
    check(25)
}
#[test]
fn suite_0026() {
    check(26)
}
#[test]
fn suite_0027() {
    check(27)
}
#[test]
fn suite_0028() {
    check(28)
}
#[test]
fn suite_0029() {
    check(29)
}
#[test]
fn suite_0030() {
    check(30)
}
#[test]
fn suite_0031() {
    check(31)
}
#[test]
fn suite_0032() {
    check(32)
}
#[test]
fn suite_0033() {
    check(33)
}
#[test]
fn suite_0034() {
    check(34)
}
#[test]
fn suite_0035() {
    check(35)
}
#[test]
fn suite_0036() {
    check(36)
}
#[test]
fn suite_0037() {
    check(37)
}
#[test]
fn suite_0038() {
    check(38)
}
#[test]
fn suite_0039() {
    check(39)
}
#[test]
fn suite_0040() {
    check(40)
}
#[test]
fn suite_0041() {
    check(41)
}
#[test]
fn suite_0042() {
    check(42)
}
#[test]
fn suite_0043() {
    check(43)
}
#[test]
fn suite_0044() {
    check(44)
}
#[test]
fn suite_0045() {
    check(45)
}
#[test]
fn suite_0046() {
    check(46)
}
#[test]
fn suite_0047() {
    check(47)
}
#[test]
fn suite_0048() {
    check(48)
}
#[test]
fn suite_0049() {
    check(49)
}
#[test]
fn suite_0050() {
    check(50)
}
#[test]
fn suite_0051() {
    check(51)
}
#[test]
fn suite_0052() {
    check(52)
}
#[test]
fn suite_0053() {
    check(53)
}
#[test]
fn suite_0054() {
    check(54)
}
#[test]
fn suite_0055() {
    check(55)
}
#[test]
fn suite_0056() {
    check(56)
}
#[test]
fn suite_0057() {
    check(57)
}
#[test]
fn suite_0058() {
    check(58)
}
#[test]
fn suite_0059() {
    check(59)
}
#[test]
fn suite_0060() {
    check(60)
}
#[test]
fn suite_0061() {
    check(61)
}
#[test]
fn suite_0062() {
    check(62)
}
#[test]
fn suite_0063() {
    check(63)
}
#[test]
fn suite_0064() {
    check(64)
}
#[test]
fn suite_0065() {
    check(65)
}
#[test]
fn suite_0066() {
    check(66)
}
#[test]
fn suite_0067() {
    check(67)
}
#[test]
fn suite_0068() {
    check(68)
}
#[test]
fn suite_0069() {
    check(69)
}
#[test]
fn suite_0070() {
    check(70)
}
#[test]
fn suite_0071() {
    check(71)
}
#[test]
fn suite_0072() {
    check(72)
}
#[test]
fn suite_0073() {
    check(73)
}
#[test]
fn suite_0074() {
    check(74)
}
#[test]
fn suite_0075() {
    check(75)
}
#[test]
fn suite_0076() {
    check(76)
}
#[test]
fn suite_0077() {
    check(77)
}
#[test]
fn suite_0078() {
    check(78)
}
#[test]
fn suite_0079() {
    check(79)
}
#[test]
fn suite_0080() {
    check(80)
}
#[test]
fn suite_0081() {
    check(81)
}
#[test]
fn suite_0082() {
    check(82)
}
#[test]
fn suite_0083() {
    check(83)
}
#[test]
fn suite_0084() {
    check(84)
}
#[test]
fn suite_0085() {
    check(85)
}
#[test]
fn suite_0086() {
    check(86)
}
#[test]
fn suite_0087() {
    check(87)
}
#[test]
fn suite_0088() {
    check(88)
}
#[test]
fn suite_0089() {
    check(89)
}
#[test]
fn suite_0090() {
    check(90)
}
#[test]
fn suite_0091() {
    check(91)
}
#[test]
fn suite_0092() {
    check(92)
}
#[test]
fn suite_0093() {
    check(93)
}
#[test]
fn suite_0094() {
    check(94)
}
#[test]
fn suite_0095() {
    check(95)
}
#[test]
fn suite_0096() {
    check(96)
}
#[test]
fn suite_0097() {
    check(97)
}
#[test]
fn suite_0098() {
    check(98)
}
#[test]
fn suite_0099() {
    check(99)
}
#[test]
fn suite_0100() {
    check(100)
}
#[test]
fn suite_0101() {
    check(101)
}
#[test]
fn suite_0102() {
    check(102)
}
#[test]
fn suite_0103() {
    check(103)
}
#[test]
fn suite_0104() {
    check(104)
}
#[test]
fn suite_0105() {
    check(105)
}
#[test]
fn suite_0106() {
    check(106)
}
#[test]
fn suite_0107() {
    check(107)
}
#[test]
fn suite_0108() {
    check(108)
}
#[test]
fn suite_0109() {
    check(109)
}
#[test]
fn suite_0110() {
    check(110)
}
#[test]
fn suite_0111() {
    check(111)
}
#[test]
fn suite_0112() {
    check(112)
}
#[test]
fn suite_0113() {
    check(113)
}
#[test]
fn suite_0114() {
    check(114)
}
#[test]
fn suite_0115() {
    check(115)
}
#[test]
fn suite_0116() {
    check(116)
}
#[test]
fn suite_0117() {
    check(117)
}
#[test]
fn suite_0118() {
    check(118)
}
#[test]
fn suite_0119() {
    check(119)
}
#[test]
fn suite_0120() {
    check(120)
}
#[test]
fn suite_0121() {
    check(121)
}
#[test]
fn suite_0122() {
    check(122)
}
#[test]
fn suite_0123() {
    check(123)
}
#[test]
fn suite_0124() {
    check(124)
}
#[test]
fn suite_0125() {
    check(125)
}
#[test]
fn suite_0126() {
    check(126)
}
#[test]
fn suite_0127() {
    check(127)
}
#[test]
fn suite_0128() {
    check(128)
}
#[test]
fn suite_0129() {
    check(129)
}
#[test]
fn suite_0130() {
    check(130)
}
#[test]
fn suite_0131() {
    check(131)
}
#[test]
fn suite_0132() {
    check(132)
}
#[test]
fn suite_0133() {
    check(133)
}
#[test]
fn suite_0134() {
    check(134)
}
#[test]
fn suite_0135() {
    check(135)
}
#[test]
fn suite_0136() {
    check(136)
}
#[test]
fn suite_0137() {
    check(137)
}
#[test]
fn suite_0138() {
    check(138)
}
#[test]
fn suite_0139() {
    check(139)
}
#[test]
fn suite_0140() {
    check(140)
}
#[test]
fn suite_0141() {
    check(141)
}
#[test]
fn suite_0142() {
    check(142)
}
#[test]
fn suite_0143() {
    check(143)
}
#[test]
fn suite_0144() {
    check(144)
}
#[test]
fn suite_0145() {
    check(145)
}
#[test]
fn suite_0146() {
    check(146)
}
#[test]
fn suite_0147() {
    check(147)
}
#[test]
fn suite_0148() {
    check(148)
}
#[test]
fn suite_0149() {
    check(149)
}
#[test]
fn suite_0150() {
    check(150)
}
#[test]
fn suite_0151() {
    check(151)
}
#[test]
fn suite_0152() {
    check(152)
}
#[test]
fn suite_0153() {
    check(153)
}
#[test]
fn suite_0154() {
    check(154)
}
#[test]
fn suite_0155() {
    check(155)
}
#[test]
fn suite_0156() {
    check(156)
}
#[test]
fn suite_0157() {
    check(157)
}
#[test]
fn suite_0158() {
    check(158)
}
#[test]
fn suite_0159() {
    check(159)
}
#[test]
fn suite_0160() {
    check(160)
}
#[test]
fn suite_0161() {
    check(161)
}
#[test]
fn suite_0162() {
    check(162)
}
#[test]
fn suite_0163() {
    check(163)
}
#[test]
fn suite_0164() {
    check(164)
}
#[test]
fn suite_0165() {
    check(165)
}
#[test]
fn suite_0166() {
    check(166)
}
#[test]
fn suite_0167() {
    check(167)
}
#[test]
fn suite_0168() {
    check(168)
}
#[test]
fn suite_0169() {
    check(169)
}
#[test]
fn suite_0170() {
    check(170)
}
#[test]
fn suite_0171() {
    check(171)
}
#[test]
fn suite_0172() {
    check(172)
}
#[test]
fn suite_0173() {
    check(173)
}
#[test]
fn suite_0174() {
    check(174)
}
#[test]
fn suite_0175() {
    check(175)
}
#[test]
fn suite_0176() {
    check(176)
}
#[test]
fn suite_0177() {
    check(177)
}
#[test]
fn suite_0178() {
    check(178)
}
#[test]
fn suite_0179() {
    check(179)
}
#[test]
fn suite_0180() {
    check(180)
}
#[test]
fn suite_0181() {
    check(181)
}
#[test]
fn suite_0182() {
    check(182)
}
#[test]
fn suite_0183() {
    check(183)
}
#[test]
fn suite_0184() {
    check(184)
}
#[test]
fn suite_0185() {
    check(185)
}
#[test]
fn suite_0186() {
    check(186)
}
#[test]
fn suite_0187() {
    check(187)
}
#[test]
fn suite_0188() {
    check(188)
}
#[test]
fn suite_0189() {
    check(189)
}
#[test]
fn suite_0190() {
    check(190)
}
#[test]
fn suite_0191() {
    check(191)
}
#[test]
fn suite_0192() {
    check(192)
}
#[test]
fn suite_0193() {
    check(193)
}
#[test]
fn suite_0194() {
    check(194)
}
#[test]
fn suite_0195() {
    check(195)
}
#[test]
fn suite_0196() {
    check(196)
}
#[test]
fn suite_0197() {
    check(197)
}
#[test]
fn suite_0198() {
    check(198)
}
#[test]
fn suite_0199() {
    check(199)
}
#[test]
fn suite_0200() {
    check(200)
}
#[test]
fn suite_0201() {
    check(201)
}
#[test]
fn suite_0202() {
    check(202)
}
#[test]
fn suite_0203() {
    check(203)
}
#[test]
fn suite_0204() {
    check(204)
}
#[test]
fn suite_0205() {
    check(205)
}
#[test]
fn suite_0206() {
    check(206)
}
#[test]
fn suite_0207() {
    check(207)
}
#[test]
fn suite_0208() {
    check(208)
}
#[test]
fn suite_0209() {
    check(209)
}
#[test]
fn suite_0210() {
    check(210)
}
#[test]
fn suite_0211() {
    check(211)
}
#[test]
fn suite_0212() {
    check(212)
}
#[test]
fn suite_0213() {
    check(213)
}
#[test]
fn suite_0214() {
    check(214)
}
#[test]
fn suite_0215() {
    check(215)
}
#[test]
fn suite_0216() {
    check(216)
}
#[test]
fn suite_0217() {
    check(217)
}
#[test]
fn suite_0218() {
    check(218)
}
#[test]
fn suite_0219() {
    check(219)
}
#[test]
fn suite_0220() {
    check(220)
}
#[test]
fn suite_0221() {
    check(221)
}
#[test]
fn suite_0222() {
    check(222)
}
#[test]
fn suite_0223() {
    check(223)
}
#[test]
fn suite_0224() {
    check(224)
}
#[test]
fn suite_0225() {
    check(225)
}
#[test]
fn suite_0226() {
    check(226)
}
#[test]
fn suite_0227() {
    check(227)
}
#[test]
fn suite_0228() {
    check(228)
}
#[test]
fn suite_0229() {
    check(229)
}
#[test]
fn suite_0230() {
    check(230)
}
#[test]
fn suite_0231() {
    check(231)
}
#[test]
fn suite_0232() {
    check(232)
}
#[test]
fn suite_0233() {
    check(233)
}
#[test]
fn suite_0234() {
    check(234)
}
#[test]
fn suite_0235() {
    check(235)
}
#[test]
fn suite_0236() {
    check(236)
}
#[test]
fn suite_0237() {
    check(237)
}
#[test]
fn suite_0238() {
    check(238)
}
#[test]
fn suite_0239() {
    check(239)
}
#[test]
fn suite_0240() {
    check(240)
}
#[test]
fn suite_0241() {
    check(241)
}
#[test]
fn suite_0242() {
    check(242)
}
#[test]
fn suite_0243() {
    check(243)
}
#[test]
fn suite_0244() {
    check(244)
}
#[test]
fn suite_0245() {
    check(245)
}
#[test]
fn suite_0246() {
    check(246)
}
#[test]
fn suite_0247() {
    check(247)
}
#[test]
fn suite_0248() {
    check(248)
}
#[test]
fn suite_0249() {
    check(249)
}
#[test]
fn suite_0250() {
    check(250)
}
#[test]
fn suite_0251() {
    check(251)
}
#[test]
fn suite_0252() {
    check(252)
}
#[test]
fn suite_0253() {
    check(253)
}
#[test]
fn suite_0254() {
    check(254)
}
#[test]
fn suite_0255() {
    check(255)
}
#[test]
fn suite_0256() {
    check(256)
}
#[test]
fn suite_0257() {
    check(257)
}
#[test]
fn suite_0258() {
    check(258)
}
#[test]
fn suite_0259() {
    check(259)
}
#[test]
fn suite_0260() {
    check(260)
}
#[test]
fn suite_0261() {
    check(261)
}
#[test]
fn suite_0262() {
    check(262)
}
#[test]
fn suite_0263() {
    check(263)
}
#[test]
fn suite_0264() {
    check(264)
}
#[test]
fn suite_0265() {
    check(265)
}
#[test]
fn suite_0266() {
    check(266)
}
#[test]
fn suite_0267() {
    check(267)
}
#[test]
fn suite_0268() {
    check(268)
}
#[test]
fn suite_0269() {
    check(269)
}
#[test]
fn suite_0270() {
    check(270)
}
#[test]
fn suite_0271() {
    check(271)
}
#[test]
fn suite_0272() {
    check(272)
}
#[test]
fn suite_0273() {
    check(273)
}
#[test]
fn suite_0274() {
    check(274)
}
#[test]
fn suite_0275() {
    check(275)
}
#[test]
fn suite_0276() {
    check(276)
}
#[test]
fn suite_0277() {
    check(277)
}
#[test]
fn suite_0278() {
    check(278)
}
#[test]
fn suite_0279() {
    check(279)
}
#[test]
fn suite_0280() {
    check(280)
}
#[test]
fn suite_0281() {
    check(281)
}
#[test]
fn suite_0282() {
    check(282)
}
#[test]
fn suite_0283() {
    check(283)
}
#[test]
fn suite_0284() {
    check(284)
}
#[test]
fn suite_0285() {
    check(285)
}
#[test]
fn suite_0286() {
    check(286)
}
#[test]
fn suite_0287() {
    check(287)
}
#[test]
fn suite_0288() {
    check(288)
}
#[test]
fn suite_0289() {
    check(289)
}
#[test]
fn suite_0290() {
    check(290)
}
#[test]
fn suite_0291() {
    check(291)
}
#[test]
fn suite_0292() {
    check(292)
}
#[test]
fn suite_0293() {
    check(293)
}
#[test]
fn suite_0294() {
    check(294)
}
#[test]
fn suite_0295() {
    check(295)
}
#[test]
fn suite_0296() {
    check(296)
}
#[test]
fn suite_0297() {
    check(297)
}
#[test]
fn suite_0298() {
    check(298)
}
#[test]
fn suite_0299() {
    check(299)
}
#[test]
fn suite_0300() {
    check(300)
}
#[test]
fn suite_0301() {
    check(301)
}
#[test]
fn suite_0302() {
    check(302)
}
#[test]
fn suite_0303() {
    check(303)
}
#[test]
fn suite_0304() {
    check(304)
}
#[test]
fn suite_0305() {
    check(305)
}
#[test]
fn suite_0306() {
    check(306)
}
#[test]
fn suite_0307() {
    check(307)
}
#[test]
fn suite_0308() {
    check(308)
}
#[test]
fn suite_0309() {
    check(309)
}
#[test]
fn suite_0310() {
    check(310)
}
#[test]
fn suite_0311() {
    check(311)
}
#[test]
fn suite_0312() {
    check(312)
}
#[test]
fn suite_0313() {
    check(313)
}
#[test]
fn suite_0314() {
    check(314)
}
#[test]
fn suite_0315() {
    check(315)
}
#[test]
fn suite_0316() {
    check(316)
}
#[test]
fn suite_0317() {
    check(317)
}
#[test]
fn suite_0318() {
    check(318)
}
#[test]
fn suite_0319() {
    check(319)
}
#[test]
fn suite_0320() {
    check(320)
}
#[test]
fn suite_0321() {
    check(321)
}
#[test]
fn suite_0322() {
    check(322)
}
#[test]
fn suite_0323() {
    check(323)
}
#[test]
fn suite_0324() {
    check(324)
}
#[test]
fn suite_0325() {
    check(325)
}
#[test]
fn suite_0326() {
    check(326)
}
#[test]
fn suite_0327() {
    check(327)
}
#[test]
fn suite_0328() {
    check(328)
}
#[test]
fn suite_0329() {
    check(329)
}
#[test]
fn suite_0330() {
    check(330)
}
#[test]
fn suite_0331() {
    check(331)
}
#[test]
fn suite_0332() {
    check(332)
}
#[test]
fn suite_0333() {
    check(333)
}
#[test]
fn suite_0334() {
    check(334)
}
#[test]
fn suite_0335() {
    check(335)
}
#[test]
fn suite_0336() {
    check(336)
}
#[test]
fn suite_0337() {
    check(337)
}
#[test]
fn suite_0338() {
    check(338)
}
#[test]
fn suite_0339() {
    check(339)
}
#[test]
fn suite_0340() {
    check(340)
}
#[test]
fn suite_0341() {
    check(341)
}
#[test]
fn suite_0342() {
    check(342)
}
#[test]
fn suite_0343() {
    check(343)
}
#[test]
fn suite_0344() {
    check(344)
}
#[test]
fn suite_0345() {
    check(345)
}
#[test]
fn suite_0346() {
    check(346)
}
#[test]
fn suite_0347() {
    check(347)
}
#[test]
fn suite_0348() {
    check(348)
}
#[test]
fn suite_0349() {
    check(349)
}
#[test]
fn suite_0350() {
    check(350)
}
#[test]
fn suite_0351() {
    check(351)
}
#[test]
fn suite_0352() {
    check(352)
}
#[test]
fn suite_0353() {
    check(353)
}
#[test]
fn suite_0354() {
    check(354)
}
#[test]
fn suite_0355() {
    check(355)
}
#[test]
fn suite_0356() {
    check(356)
}
#[test]
fn suite_0357() {
    check(357)
}
#[test]
fn suite_0358() {
    check(358)
}
#[test]
fn suite_0359() {
    check(359)
}
#[test]
fn suite_0360() {
    check(360)
}
#[test]
fn suite_0361() {
    check(361)
}
#[test]
fn suite_0362() {
    check(362)
}
#[test]
fn suite_0363() {
    check(363)
}
#[test]
fn suite_0364() {
    check(364)
}
#[test]
fn suite_0365() {
    check(365)
}
#[test]
fn suite_0366() {
    check(366)
}
#[test]
fn suite_0367() {
    check(367)
}
#[test]
fn suite_0368() {
    check(368)
}
#[test]
fn suite_0369() {
    check(369)
}
#[test]
fn suite_0370() {
    check(370)
}
#[test]
fn suite_0371() {
    check(371)
}
#[test]
fn suite_0372() {
    check(372)
}
#[test]
fn suite_0373() {
    check(373)
}
#[test]
fn suite_0374() {
    check(374)
}
#[test]
fn suite_0375() {
    check(375)
}
#[test]
fn suite_0376() {
    check(376)
}
#[test]
fn suite_0377() {
    check(377)
}
#[test]
fn suite_0378() {
    check(378)
}
#[test]
fn suite_0379() {
    check(379)
}
#[test]
fn suite_0380() {
    check(380)
}
#[test]
fn suite_0381() {
    check(381)
}
#[test]
fn suite_0382() {
    check(382)
}
#[test]
fn suite_0383() {
    check(383)
}
#[test]
fn suite_0384() {
    check(384)
}
#[test]
fn suite_0385() {
    check(385)
}
#[test]
fn suite_0386() {
    check(386)
}
#[test]
fn suite_0387() {
    check(387)
}
#[test]
fn suite_0388() {
    check(388)
}
#[test]
fn suite_0389() {
    check(389)
}
#[test]
fn suite_0390() {
    check(390)
}
#[test]
fn suite_0391() {
    check(391)
}
#[test]
fn suite_0392() {
    check(392)
}
#[test]
fn suite_0393() {
    check(393)
}
#[test]
fn suite_0394() {
    check(394)
}
#[test]
fn suite_0395() {
    check(395)
}
#[test]
fn suite_0396() {
    check(396)
}
#[test]
fn suite_0397() {
    check(397)
}
#[test]
fn suite_0398() {
    check(398)
}
#[test]
fn suite_0399() {
    check(399)
}
#[test]
fn suite_0400() {
    check(400)
}
#[test]
fn suite_0401() {
    check(401)
}
#[test]
fn suite_0402() {
    check(402)
}
#[test]
fn suite_0403() {
    check(403)
}
#[test]
fn suite_0404() {
    check(404)
}
#[test]
fn suite_0405() {
    check(405)
}
#[test]
fn suite_0406() {
    check(406)
}
#[test]
fn suite_0407() {
    check(407)
}
#[test]
fn suite_0408() {
    check(408)
}
#[test]
fn suite_0409() {
    check(409)
}
#[test]
fn suite_0410() {
    check(410)
}
#[test]
fn suite_0411() {
    check(411)
}
#[test]
fn suite_0412() {
    check(412)
}
#[test]
fn suite_0413() {
    check(413)
}
#[test]
fn suite_0414() {
    check(414)
}
#[test]
fn suite_0415() {
    check(415)
}
#[test]
fn suite_0416() {
    check(416)
}
#[test]
fn suite_0417() {
    check(417)
}
#[test]
fn suite_0418() {
    check(418)
}
#[test]
fn suite_0419() {
    check(419)
}
#[test]
fn suite_0420() {
    check(420)
}
#[test]
fn suite_0421() {
    check(421)
}
#[test]
fn suite_0422() {
    check(422)
}
#[test]
fn suite_0423() {
    check(423)
}
#[test]
fn suite_0424() {
    check(424)
}
#[test]
fn suite_0425() {
    check(425)
}
#[test]
fn suite_0426() {
    check(426)
}
#[test]
fn suite_0427() {
    check(427)
}
#[test]
fn suite_0428() {
    check(428)
}
#[test]
fn suite_0429() {
    check(429)
}
#[test]
fn suite_0430() {
    check(430)
}
#[test]
fn suite_0431() {
    check(431)
}
#[test]
fn suite_0432() {
    check(432)
}
#[test]
fn suite_0433() {
    check(433)
}
#[test]
fn suite_0434() {
    check(434)
}
#[test]
fn suite_0435() {
    check(435)
}
#[test]
fn suite_0436() {
    check(436)
}
#[test]
fn suite_0437() {
    check(437)
}
#[test]
fn suite_0438() {
    check(438)
}
#[test]
fn suite_0439() {
    check(439)
}
#[test]
fn suite_0440() {
    check(440)
}
#[test]
fn suite_0441() {
    check(441)
}
#[test]
fn suite_0442() {
    check(442)
}
#[test]
fn suite_0443() {
    check(443)
}
#[test]
fn suite_0444() {
    check(444)
}
#[test]
fn suite_0445() {
    check(445)
}
#[test]
fn suite_0446() {
    check(446)
}
#[test]
fn suite_0447() {
    check(447)
}
#[test]
fn suite_0448() {
    check(448)
}
#[test]
fn suite_0449() {
    check(449)
}
#[test]
fn suite_0450() {
    check(450)
}
#[test]
fn suite_0451() {
    check(451)
}
#[test]
fn suite_0452() {
    check(452)
}
#[test]
fn suite_0453() {
    check(453)
}
#[test]
fn suite_0454() {
    check(454)
}
#[test]
fn suite_0455() {
    check(455)
}
#[test]
fn suite_0456() {
    check(456)
}
#[test]
fn suite_0457() {
    check(457)
}
#[test]
fn suite_0458() {
    check(458)
}
#[test]
fn suite_0459() {
    check(459)
}
#[test]
fn suite_0460() {
    check(460)
}
#[test]
fn suite_0461() {
    check(461)
}
#[test]
fn suite_0462() {
    check(462)
}
#[test]
fn suite_0463() {
    check(463)
}
#[test]
fn suite_0464() {
    check(464)
}
#[test]
fn suite_0465() {
    check(465)
}
#[test]
fn suite_0466() {
    check(466)
}
#[test]
fn suite_0467() {
    check(467)
}
#[test]
fn suite_0468() {
    check(468)
}
#[test]
fn suite_0469() {
    check(469)
}
#[test]
fn suite_0470() {
    check(470)
}
#[test]
fn suite_0471() {
    check(471)
}
#[test]
fn suite_0472() {
    check(472)
}
#[test]
fn suite_0473() {
    check(473)
}
#[test]
fn suite_0474() {
    check(474)
}
#[test]
fn suite_0475() {
    check(475)
}
#[test]
fn suite_0476() {
    check(476)
}
#[test]
fn suite_0477() {
    check(477)
}
#[test]
fn suite_0478() {
    check(478)
}
#[test]
fn suite_0479() {
    check(479)
}
#[test]
fn suite_0480() {
    check(480)
}
#[test]
fn suite_0481() {
    check(481)
}
#[test]
fn suite_0482() {
    check(482)
}
#[test]
fn suite_0483() {
    check(483)
}
#[test]
fn suite_0484() {
    check(484)
}
#[test]
fn suite_0485() {
    check(485)
}
#[test]
fn suite_0486() {
    check(486)
}
#[test]
fn suite_0487() {
    check(487)
}
#[test]
fn suite_0488() {
    check(488)
}
#[test]
fn suite_0489() {
    check(489)
}
#[test]
fn suite_0490() {
    check(490)
}
#[test]
fn suite_0491() {
    check(491)
}
#[test]
fn suite_0492() {
    check(492)
}
#[test]
fn suite_0493() {
    check(493)
}
#[test]
fn suite_0494() {
    check(494)
}
#[test]
fn suite_0495() {
    check(495)
}
#[test]
fn suite_0496() {
    check(496)
}
#[test]
fn suite_0497() {
    check(497)
}
#[test]
fn suite_0498() {
    check(498)
}
#[test]
fn suite_0499() {
    check(499)
}
#[test]
fn suite_0500() {
    check(500)
}
#[test]
fn suite_0501() {
    check(501)
}
#[test]
fn suite_0502() {
    check(502)
}
#[test]
fn suite_0503() {
    check(503)
}
#[test]
fn suite_0504() {
    check(504)
}
#[test]
fn suite_0505() {
    check(505)
}
#[test]
fn suite_0506() {
    check(506)
}
#[test]
fn suite_0507() {
    check(507)
}
#[test]
fn suite_0508() {
    check(508)
}
#[test]
fn suite_0509() {
    check(509)
}
#[test]
fn suite_0510() {
    check(510)
}
#[test]
fn suite_0511() {
    check(511)
}
#[test]
fn suite_0512() {
    check(512)
}
#[test]
fn suite_0513() {
    check(513)
}
#[test]
fn suite_0514() {
    check(514)
}
#[test]
fn suite_0515() {
    check(515)
}
#[test]
fn suite_0516() {
    check(516)
}
#[test]
fn suite_0517() {
    check(517)
}
#[test]
fn suite_0518() {
    check(518)
}
#[test]
fn suite_0519() {
    check(519)
}
#[test]
fn suite_0520() {
    check(520)
}
#[test]
fn suite_0521() {
    check(521)
}
#[test]
fn suite_0522() {
    check(522)
}
#[test]
fn suite_0523() {
    check(523)
}
#[test]
fn suite_0524() {
    check(524)
}
#[test]
fn suite_0525() {
    check(525)
}
#[test]
fn suite_0526() {
    check(526)
}
#[test]
fn suite_0527() {
    check(527)
}
#[test]
fn suite_0528() {
    check(528)
}
#[test]
fn suite_0529() {
    check(529)
}
#[test]
fn suite_0530() {
    check(530)
}
#[test]
fn suite_0531() {
    check(531)
}
#[test]
fn suite_0532() {
    check(532)
}
#[test]
fn suite_0533() {
    check(533)
}
#[test]
fn suite_0534() {
    check(534)
}
#[test]
fn suite_0535() {
    check(535)
}
#[test]
fn suite_0536() {
    check(536)
}
#[test]
fn suite_0537() {
    check(537)
}
#[test]
fn suite_0538() {
    check(538)
}
#[test]
fn suite_0539() {
    check(539)
}
#[test]
fn suite_0540() {
    check(540)
}
#[test]
fn suite_0541() {
    check(541)
}
#[test]
fn suite_0542() {
    check(542)
}
#[test]
fn suite_0543() {
    check(543)
}
#[test]
fn suite_0544() {
    check(544)
}
#[test]
fn suite_0545() {
    check(545)
}
#[test]
fn suite_0546() {
    check(546)
}
#[test]
fn suite_0547() {
    check(547)
}
#[test]
fn suite_0548() {
    check(548)
}
#[test]
fn suite_0549() {
    check(549)
}
#[test]
fn suite_0550() {
    check(550)
}
#[test]
fn suite_0551() {
    check(551)
}
#[test]
fn suite_0552() {
    check(552)
}
#[test]
fn suite_0553() {
    check(553)
}
#[test]
fn suite_0554() {
    check(554)
}
#[test]
fn suite_0555() {
    check(555)
}
#[test]
fn suite_0556() {
    check(556)
}
#[test]
fn suite_0557() {
    check(557)
}
#[test]
fn suite_0558() {
    check(558)
}
#[test]
fn suite_0559() {
    check(559)
}
#[test]
fn suite_0560() {
    check(560)
}
#[test]
fn suite_0561() {
    check(561)
}
#[test]
fn suite_0562() {
    check(562)
}
#[test]
fn suite_0563() {
    check(563)
}
#[test]
fn suite_0564() {
    check(564)
}
#[test]
fn suite_0565() {
    check(565)
}
#[test]
fn suite_0566() {
    check(566)
}
#[test]
fn suite_0567() {
    check(567)
}
#[test]
fn suite_0568() {
    check(568)
}
#[test]
fn suite_0569() {
    check(569)
}
#[test]
fn suite_0570() {
    check(570)
}
#[test]
fn suite_0571() {
    check(571)
}
#[test]
fn suite_0572() {
    check(572)
}
#[test]
fn suite_0573() {
    check(573)
}
#[test]
fn suite_0574() {
    check(574)
}
#[test]
fn suite_0575() {
    check(575)
}
#[test]
fn suite_0576() {
    check(576)
}
#[test]
fn suite_0577() {
    check(577)
}
#[test]
fn suite_0578() {
    check(578)
}
#[test]
fn suite_0579() {
    check(579)
}
#[test]
fn suite_0580() {
    check(580)
}
#[test]
fn suite_0581() {
    check(581)
}
#[test]
fn suite_0582() {
    check(582)
}
#[test]
fn suite_0583() {
    check(583)
}
#[test]
fn suite_0584() {
    check(584)
}
#[test]
fn suite_0585() {
    check(585)
}
#[test]
fn suite_0586() {
    check(586)
}
#[test]
fn suite_0587() {
    check(587)
}
#[test]
fn suite_0588() {
    check(588)
}
#[test]
fn suite_0589() {
    check(589)
}
#[test]
fn suite_0590() {
    check(590)
}
#[test]
fn suite_0591() {
    check(591)
}
#[test]
fn suite_0592() {
    check(592)
}
#[test]
fn suite_0593() {
    check(593)
}
#[test]
fn suite_0594() {
    check(594)
}
#[test]
fn suite_0595() {
    check(595)
}
#[test]
fn suite_0596() {
    check(596)
}
#[test]
fn suite_0597() {
    check(597)
}
#[test]
fn suite_0598() {
    check(598)
}
#[test]
fn suite_0599() {
    check(599)
}
#[test]
fn suite_0600() {
    check(600)
}
#[test]
fn suite_0601() {
    check(601)
}
#[test]
fn suite_0602() {
    check(602)
}
#[test]
fn suite_0603() {
    check(603)
}
#[test]
fn suite_0604() {
    check(604)
}
#[test]
fn suite_0605() {
    check(605)
}
#[test]
fn suite_0606() {
    check(606)
}
#[test]
fn suite_0607() {
    check(607)
}
#[test]
fn suite_0608() {
    check(608)
}
#[test]
fn suite_0609() {
    check(609)
}
#[test]
fn suite_0610() {
    check(610)
}
#[test]
fn suite_0611() {
    check(611)
}
#[test]
fn suite_0612() {
    check(612)
}
#[test]
fn suite_0613() {
    check(613)
}
#[test]
fn suite_0614() {
    check(614)
}
#[test]
fn suite_0615() {
    check(615)
}
#[test]
fn suite_0616() {
    check(616)
}
#[test]
fn suite_0617() {
    check(617)
}
#[test]
fn suite_0618() {
    check(618)
}
#[test]
fn suite_0619() {
    check(619)
}
#[test]
fn suite_0620() {
    check(620)
}
#[test]
fn suite_0621() {
    check(621)
}
#[test]
fn suite_0622() {
    check(622)
}
#[test]
fn suite_0623() {
    check(623)
}
#[test]
fn suite_0624() {
    check(624)
}
#[test]
fn suite_0625() {
    check(625)
}
#[test]
fn suite_0626() {
    check(626)
}
#[test]
fn suite_0627() {
    check(627)
}
#[test]
fn suite_0628() {
    check(628)
}
#[test]
fn suite_0629() {
    check(629)
}
#[test]
fn suite_0630() {
    check(630)
}
#[test]
fn suite_0631() {
    check(631)
}
#[test]
fn suite_0632() {
    check(632)
}
#[test]
fn suite_0633() {
    check(633)
}
#[test]
fn suite_0634() {
    check(634)
}
#[test]
fn suite_0635() {
    check(635)
}
#[test]
fn suite_0636() {
    check(636)
}
#[test]
fn suite_0637() {
    check(637)
}
#[test]
fn suite_0638() {
    check(638)
}
#[test]
fn suite_0639() {
    check(639)
}
#[test]
fn suite_0640() {
    check(640)
}
#[test]
fn suite_0641() {
    check(641)
}
#[test]
fn suite_0642() {
    check(642)
}
#[test]
fn suite_0643() {
    check(643)
}
#[test]
fn suite_0644() {
    check(644)
}
#[test]
fn suite_0645() {
    check(645)
}
#[test]
fn suite_0646() {
    check(646)
}
#[test]
fn suite_0647() {
    check(647)
}
#[test]
fn suite_0648() {
    check(648)
}
#[test]
fn suite_0649() {
    check(649)
}
#[test]
fn suite_0650() {
    check(650)
}
#[test]
fn suite_0651() {
    check(651)
}
#[test]
fn suite_0652() {
    check(652)
}
#[test]
fn suite_0653() {
    check(653)
}
#[test]
fn suite_0654() {
    check(654)
}
#[test]
fn suite_0655() {
    check(655)
}
#[test]
fn suite_0656() {
    check(656)
}
#[test]
fn suite_0657() {
    check(657)
}
#[test]
fn suite_0658() {
    check(658)
}
#[test]
fn suite_0659() {
    check(659)
}
#[test]
fn suite_0660() {
    check(660)
}
#[test]
fn suite_0661() {
    check(661)
}
#[test]
fn suite_0662() {
    check(662)
}
#[test]
fn suite_0663() {
    check(663)
}
#[test]
fn suite_0664() {
    check(664)
}
#[test]
fn suite_0665() {
    check(665)
}
#[test]
fn suite_0666() {
    check(666)
}
#[test]
fn suite_0667() {
    check(667)
}
#[test]
fn suite_0668() {
    check(668)
}
#[test]
fn suite_0669() {
    check(669)
}
#[test]
fn suite_0670() {
    check(670)
}
#[test]
fn suite_0671() {
    check(671)
}
#[test]
fn suite_0672() {
    check(672)
}
#[test]
fn suite_0673() {
    check(673)
}
#[test]
fn suite_0674() {
    check(674)
}
#[test]
fn suite_0675() {
    check(675)
}
#[test]
fn suite_0676() {
    check(676)
}
#[test]
fn suite_0677() {
    check(677)
}
#[test]
fn suite_0678() {
    check(678)
}
#[test]
fn suite_0679() {
    check(679)
}
#[test]
fn suite_0680() {
    check(680)
}
#[test]
fn suite_0681() {
    check(681)
}
#[test]
fn suite_0682() {
    check(682)
}
#[test]
fn suite_0683() {
    check(683)
}
#[test]
fn suite_0684() {
    check(684)
}
#[test]
fn suite_0685() {
    check(685)
}
#[test]
fn suite_0686() {
    check(686)
}
#[test]
fn suite_0687() {
    check(687)
}
#[test]
fn suite_0688() {
    check(688)
}
#[test]
fn suite_0689() {
    check(689)
}
#[test]
fn suite_0690() {
    check(690)
}
#[test]
fn suite_0691() {
    check(691)
}
#[test]
fn suite_0692() {
    check(692)
}
#[test]
fn suite_0693() {
    check(693)
}
#[test]
fn suite_0694() {
    check(694)
}
#[test]
fn suite_0695() {
    check(695)
}
#[test]
fn suite_0696() {
    check(696)
}
#[test]
fn suite_0697() {
    check(697)
}
#[test]
fn suite_0698() {
    check(698)
}
#[test]
fn suite_0699() {
    check(699)
}
#[test]
fn suite_0700() {
    check(700)
}
#[test]
fn suite_0701() {
    check(701)
}
#[test]
fn suite_0702() {
    check(702)
}
#[test]
fn suite_0703() {
    check(703)
}
#[test]
fn suite_0704() {
    check(704)
}
#[test]
fn suite_0705() {
    check(705)
}
#[test]
fn suite_0706() {
    check(706)
}
#[test]
fn suite_0707() {
    check(707)
}
#[test]
fn suite_0708() {
    check(708)
}
#[test]
fn suite_0709() {
    check(709)
}
#[test]
fn suite_0710() {
    check(710)
}
#[test]
fn suite_0711() {
    check(711)
}
#[test]
fn suite_0712() {
    check(712)
}
#[test]
fn suite_0713() {
    check(713)
}
#[test]
fn suite_0714() {
    check(714)
}
#[test]
fn suite_0715() {
    check(715)
}
#[test]
fn suite_0716() {
    check(716)
}
#[test]
fn suite_0717() {
    check(717)
}
#[test]
fn suite_0718() {
    check(718)
}
#[test]
fn suite_0719() {
    check(719)
}
#[test]
fn suite_0720() {
    check(720)
}
#[test]
fn suite_0721() {
    check(721)
}
#[test]
fn suite_0722() {
    check(722)
}
#[test]
fn suite_0723() {
    check(723)
}
#[test]
fn suite_0724() {
    check(724)
}
#[test]
fn suite_0725() {
    check(725)
}
#[test]
fn suite_0726() {
    check(726)
}
#[test]
fn suite_0727() {
    check(727)
}
#[test]
fn suite_0728() {
    check(728)
}
#[test]
fn suite_0729() {
    check(729)
}
#[test]
fn suite_0730() {
    check(730)
}
#[test]
fn suite_0731() {
    check(731)
}
#[test]
fn suite_0732() {
    check(732)
}
#[test]
fn suite_0733() {
    check(733)
}
#[test]
fn suite_0734() {
    check(734)
}
#[test]
fn suite_0735() {
    check(735)
}
#[test]
fn suite_0736() {
    check(736)
}
#[test]
fn suite_0737() {
    check(737)
}
#[test]
fn suite_0738() {
    check(738)
}
#[test]
fn suite_0739() {
    check(739)
}
#[test]
fn suite_0740() {
    check(740)
}
#[test]
fn suite_0741() {
    check(741)
}
#[test]
fn suite_0742() {
    check(742)
}
#[test]
fn suite_0743() {
    check(743)
}
#[test]
fn suite_0744() {
    check(744)
}
#[test]
fn suite_0745() {
    check(745)
}
#[test]
fn suite_0746() {
    check(746)
}
#[test]
fn suite_0747() {
    check(747)
}
#[test]
fn suite_0748() {
    check(748)
}
#[test]
fn suite_0749() {
    check(749)
}
#[test]
fn suite_0750() {
    check(750)
}
#[test]
fn suite_0751() {
    check(751)
}
#[test]
fn suite_0752() {
    check(752)
}
#[test]
fn suite_0753() {
    check(753)
}
#[test]
fn suite_0754() {
    check(754)
}
#[test]
fn suite_0755() {
    check(755)
}
#[test]
fn suite_0756() {
    check(756)
}
#[test]
fn suite_0757() {
    check(757)
}
#[test]
fn suite_0758() {
    check(758)
}
#[test]
fn suite_0759() {
    check(759)
}
#[test]
fn suite_0760() {
    check(760)
}
#[test]
fn suite_0761() {
    check(761)
}
#[test]
fn suite_0762() {
    check(762)
}
#[test]
fn suite_0763() {
    check(763)
}
#[test]
fn suite_0764() {
    check(764)
}
#[test]
fn suite_0765() {
    check(765)
}
#[test]
fn suite_0766() {
    check(766)
}
#[test]
fn suite_0767() {
    check(767)
}
#[test]
fn suite_0768() {
    check(768)
}
#[test]
fn suite_0769() {
    check(769)
}
#[test]
fn suite_0770() {
    check(770)
}
#[test]
fn suite_0771() {
    check(771)
}
#[test]
fn suite_0772() {
    check(772)
}
#[test]
fn suite_0773() {
    check(773)
}
#[test]
fn suite_0774() {
    check(774)
}
#[test]
fn suite_0775() {
    check(775)
}
#[test]
fn suite_0776() {
    check(776)
}
#[test]
fn suite_0777() {
    check(777)
}
#[test]
fn suite_0778() {
    check(778)
}
#[test]
fn suite_0779() {
    check(779)
}
#[test]
fn suite_0780() {
    check(780)
}
#[test]
fn suite_0781() {
    check(781)
}
#[test]
fn suite_0782() {
    check(782)
}
#[test]
fn suite_0783() {
    check(783)
}
#[test]
fn suite_0784() {
    check(784)
}
#[test]
fn suite_0785() {
    check(785)
}
#[test]
fn suite_0786() {
    check(786)
}
#[test]
fn suite_0787() {
    check(787)
}
#[test]
fn suite_0788() {
    check(788)
}
#[test]
fn suite_0789() {
    check(789)
}
#[test]
fn suite_0790() {
    check(790)
}
#[test]
fn suite_0791() {
    check(791)
}
#[test]
fn suite_0792() {
    check(792)
}
#[test]
fn suite_0793() {
    check(793)
}
#[test]
fn suite_0794() {
    check(794)
}
#[test]
fn suite_0795() {
    check(795)
}
#[test]
fn suite_0796() {
    check(796)
}
#[test]
fn suite_0797() {
    check(797)
}
#[test]
fn suite_0798() {
    check(798)
}
#[test]
fn suite_0799() {
    check(799)
}
#[test]
fn suite_0800() {
    check(800)
}
#[test]
fn suite_0801() {
    check(801)
}
#[test]
fn suite_0802() {
    check(802)
}
#[test]
fn suite_0803() {
    check(803)
}
#[test]
fn suite_0804() {
    check(804)
}
#[test]
fn suite_0805() {
    check(805)
}
#[test]
fn suite_0806() {
    check(806)
}
#[test]
fn suite_0807() {
    check(807)
}
#[test]
fn suite_0808() {
    check(808)
}
#[test]
fn suite_0809() {
    check(809)
}
#[test]
fn suite_0810() {
    check(810)
}
#[test]
fn suite_0811() {
    check(811)
}
#[test]
fn suite_0812() {
    check(812)
}
#[test]
fn suite_0813() {
    check(813)
}
#[test]
fn suite_0814() {
    check(814)
}
#[test]
fn suite_0815() {
    check(815)
}
#[test]
fn suite_0816() {
    check(816)
}
#[test]
fn suite_0817() {
    check(817)
}
#[test]
fn suite_0818() {
    check(818)
}
#[test]
fn suite_0819() {
    check(819)
}
#[test]
fn suite_0820() {
    check(820)
}
#[test]
fn suite_0821() {
    check(821)
}
#[test]
fn suite_0822() {
    check(822)
}
#[test]
fn suite_0823() {
    check(823)
}
#[test]
fn suite_0824() {
    check(824)
}
#[test]
fn suite_0825() {
    check(825)
}
#[test]
fn suite_0826() {
    check(826)
}
#[test]
fn suite_0827() {
    check(827)
}
#[test]
fn suite_0828() {
    check(828)
}
#[test]
fn suite_0829() {
    check(829)
}
#[test]
fn suite_0830() {
    check(830)
}
#[test]
fn suite_0831() {
    check(831)
}
#[test]
fn suite_0832() {
    check(832)
}
#[test]
fn suite_0833() {
    check(833)
}
#[test]
fn suite_0834() {
    check(834)
}
#[test]
fn suite_0835() {
    check(835)
}
#[test]
fn suite_0836() {
    check(836)
}
#[test]
fn suite_0837() {
    check(837)
}
#[test]
fn suite_0838() {
    check(838)
}
#[test]
fn suite_0839() {
    check(839)
}
#[test]
fn suite_0840() {
    check(840)
}
#[test]
fn suite_0841() {
    check(841)
}
#[test]
fn suite_0842() {
    check(842)
}
#[test]
fn suite_0843() {
    check(843)
}
#[test]
fn suite_0844() {
    check(844)
}
#[test]
fn suite_0845() {
    check(845)
}
#[test]
fn suite_0846() {
    check(846)
}
#[test]
fn suite_0847() {
    check(847)
}
#[test]
fn suite_0848() {
    check(848)
}
#[test]
fn suite_0849() {
    check(849)
}
#[test]
fn suite_0850() {
    check(850)
}
#[test]
fn suite_0851() {
    check(851)
}
#[test]
fn suite_0852() {
    check(852)
}
#[test]
fn suite_0853() {
    check(853)
}
#[test]
fn suite_0854() {
    check(854)
}
#[test]
fn suite_0855() {
    check(855)
}
#[test]
fn suite_0856() {
    check(856)
}
#[test]
fn suite_0857() {
    check(857)
}
#[test]
fn suite_0858() {
    check(858)
}
#[test]
fn suite_0859() {
    check(859)
}
#[test]
fn suite_0860() {
    check(860)
}
#[test]
fn suite_0861() {
    check(861)
}
#[test]
fn suite_0862() {
    check(862)
}
#[test]
fn suite_0863() {
    check(863)
}
#[test]
fn suite_0864() {
    check(864)
}
#[test]
fn suite_0865() {
    check(865)
}
#[test]
fn suite_0866() {
    check(866)
}
#[test]
fn suite_0867() {
    check(867)
}
#[test]
fn suite_0868() {
    check(868)
}
#[test]
fn suite_0869() {
    check(869)
}
#[test]
fn suite_0870() {
    check(870)
}
#[test]
fn suite_0871() {
    check(871)
}
#[test]
fn suite_0872() {
    check(872)
}
#[test]
fn suite_0873() {
    check(873)
}
#[test]
fn suite_0874() {
    check(874)
}
#[test]
fn suite_0875() {
    check(875)
}
#[test]
fn suite_0876() {
    check(876)
}
#[test]
fn suite_0877() {
    check(877)
}
#[test]
fn suite_0878() {
    check(878)
}
#[test]
fn suite_0879() {
    check(879)
}
#[test]
fn suite_0880() {
    check(880)
}
#[test]
fn suite_0881() {
    check(881)
}
#[test]
fn suite_0882() {
    check(882)
}
#[test]
fn suite_0883() {
    check(883)
}
#[test]
fn suite_0884() {
    check(884)
}
#[test]
fn suite_0885() {
    check(885)
}
#[test]
fn suite_0886() {
    check(886)
}
#[test]
fn suite_0887() {
    check(887)
}
#[test]
fn suite_0888() {
    check(888)
}
#[test]
fn suite_0889() {
    check(889)
}
#[test]
fn suite_0890() {
    check(890)
}
#[test]
fn suite_0891() {
    check(891)
}
#[test]
fn suite_0892() {
    check(892)
}
#[test]
fn suite_0893() {
    check(893)
}
#[test]
fn suite_0894() {
    check(894)
}
#[test]
fn suite_0895() {
    check(895)
}
#[test]
fn suite_0896() {
    check(896)
}
#[test]
fn suite_0897() {
    check(897)
}
#[test]
fn suite_0898() {
    check(898)
}
#[test]
fn suite_0899() {
    check(899)
}
#[test]
fn suite_0900() {
    check(900)
}
#[test]
fn suite_0901() {
    check(901)
}
#[test]
fn suite_0902() {
    check(902)
}
#[test]
fn suite_0903() {
    check(903)
}
#[test]
fn suite_0904() {
    check(904)
}
#[test]
fn suite_0905() {
    check(905)
}
#[test]
fn suite_0906() {
    check(906)
}
#[test]
fn suite_0907() {
    check(907)
}
#[test]
fn suite_0908() {
    check(908)
}
#[test]
fn suite_0909() {
    check(909)
}
#[test]
fn suite_0910() {
    check(910)
}
#[test]
fn suite_0911() {
    check(911)
}
#[test]
fn suite_0912() {
    check(912)
}
#[test]
fn suite_0913() {
    check(913)
}
#[test]
fn suite_0914() {
    check(914)
}
#[test]
fn suite_0915() {
    check(915)
}
#[test]
fn suite_0916() {
    check(916)
}
#[test]
fn suite_0917() {
    check(917)
}
#[test]
fn suite_0918() {
    check(918)
}
#[test]
fn suite_0919() {
    check(919)
}
#[test]
fn suite_0920() {
    check(920)
}
#[test]
fn suite_0921() {
    check(921)
}
#[test]
fn suite_0922() {
    check(922)
}
#[test]
fn suite_0923() {
    check(923)
}
#[test]
fn suite_0924() {
    check(924)
}
#[test]
fn suite_0925() {
    check(925)
}
#[test]
fn suite_0926() {
    check(926)
}
#[test]
fn suite_0927() {
    check(927)
}
#[test]
fn suite_0928() {
    check(928)
}
#[test]
fn suite_0929() {
    check(929)
}
#[test]
fn suite_0930() {
    check(930)
}
#[test]
fn suite_0931() {
    check(931)
}
#[test]
fn suite_0932() {
    check(932)
}
#[test]
fn suite_0933() {
    check(933)
}
#[test]
fn suite_0934() {
    check(934)
}
#[test]
fn suite_0935() {
    check(935)
}
#[test]
fn suite_0936() {
    check(936)
}
#[test]
fn suite_0937() {
    check(937)
}
#[test]
fn suite_0938() {
    check(938)
}
#[test]
fn suite_0939() {
    check(939)
}
#[test]
fn suite_0940() {
    check(940)
}
#[test]
fn suite_0941() {
    check(941)
}
#[test]
fn suite_0942() {
    check(942)
}
#[test]
fn suite_0943() {
    check(943)
}
#[test]
fn suite_0944() {
    check(944)
}
#[test]
fn suite_0945() {
    check(945)
}
#[test]
fn suite_0946() {
    check(946)
}
#[test]
fn suite_0947() {
    check(947)
}
#[test]
fn suite_0948() {
    check(948)
}
#[test]
fn suite_0949() {
    check(949)
}
#[test]
fn suite_0950() {
    check(950)
}
#[test]
fn suite_0951() {
    check(951)
}
#[test]
fn suite_0952() {
    check(952)
}
#[test]
fn suite_0953() {
    check(953)
}
#[test]
fn suite_0954() {
    check(954)
}
#[test]
fn suite_0955() {
    check(955)
}
#[test]
fn suite_0956() {
    check(956)
}
#[test]
fn suite_0957() {
    check(957)
}
#[test]
fn suite_0958() {
    check(958)
}
#[test]
fn suite_0959() {
    check(959)
}
#[test]
fn suite_0960() {
    check(960)
}
#[test]
fn suite_0961() {
    check(961)
}
#[test]
fn suite_0962() {
    check(962)
}
#[test]
fn suite_0963() {
    check(963)
}
#[test]
fn suite_0964() {
    check(964)
}
#[test]
fn suite_0965() {
    check(965)
}
#[test]
fn suite_0966() {
    check(966)
}
#[test]
fn suite_0967() {
    check(967)
}
#[test]
fn suite_0968() {
    check(968)
}
#[test]
fn suite_0969() {
    check(969)
}
#[test]
fn suite_0970() {
    check(970)
}
#[test]
fn suite_0971() {
    check(971)
}
#[test]
fn suite_0972() {
    check(972)
}
#[test]
fn suite_0973() {
    check(973)
}
#[test]
fn suite_0974() {
    check(974)
}
#[test]
fn suite_0975() {
    check(975)
}
#[test]
fn suite_0976() {
    check(976)
}
#[test]
fn suite_0977() {
    check(977)
}
#[test]
fn suite_0978() {
    check(978)
}
#[test]
fn suite_0979() {
    check(979)
}
#[test]
fn suite_0980() {
    check(980)
}
#[test]
fn suite_0981() {
    check(981)
}
#[test]
fn suite_0982() {
    check(982)
}
#[test]
fn suite_0983() {
    check(983)
}
#[test]
fn suite_0984() {
    check(984)
}
#[test]
fn suite_0985() {
    check(985)
}
#[test]
fn suite_0986() {
    check(986)
}
#[test]
fn suite_0987() {
    check(987)
}
#[test]
fn suite_0988() {
    check(988)
}
#[test]
fn suite_0989() {
    check(989)
}
#[test]
fn suite_0990() {
    check(990)
}
#[test]
fn suite_0991() {
    check(991)
}
#[test]
fn suite_0992() {
    check(992)
}
#[test]
fn suite_0993() {
    check(993)
}
#[test]
fn suite_0994() {
    check(994)
}
#[test]
fn suite_0995() {
    check(995)
}
#[test]
fn suite_0996() {
    check(996)
}
#[test]
fn suite_0997() {
    check(997)
}
#[test]
fn suite_0998() {
    check(998)
}
#[test]
fn suite_0999() {
    check(999)
}
#[test]
fn suite_1000() {
    check(1000)
}
#[test]
fn suite_1001() {
    check(1001)
}
#[test]
fn suite_1002() {
    check(1002)
}
#[test]
fn suite_1003() {
    check(1003)
}
#[test]
fn suite_1004() {
    check(1004)
}
#[test]
fn suite_1005() {
    check(1005)
}
#[test]
fn suite_1006() {
    check(1006)
}
#[test]
fn suite_1007() {
    check(1007)
}
#[test]
fn suite_1008() {
    check(1008)
}
#[test]
fn suite_1009() {
    check(1009)
}
#[test]
fn suite_1010() {
    check(1010)
}
#[test]
fn suite_1011() {
    check(1011)
}
#[test]
fn suite_1012() {
    check(1012)
}
#[test]
fn suite_1013() {
    check(1013)
}
#[test]
fn suite_1014() {
    check(1014)
}
#[test]
fn suite_1015() {
    check(1015)
}
#[test]
fn suite_1016() {
    check(1016)
}
#[test]
fn suite_1017() {
    check(1017)
}
#[test]
fn suite_1018() {
    check(1018)
}
#[test]
fn suite_1019() {
    check(1019)
}
#[test]
fn suite_1020() {
    check(1020)
}
#[test]
fn suite_1021() {
    check(1021)
}
#[test]
fn suite_1022() {
    check(1022)
}
#[test]
fn suite_1023() {
    check(1023)
}
#[test]
fn suite_1024() {
    check(1024)
}
#[test]
fn suite_1025() {
    check(1025)
}
#[test]
fn suite_1026() {
    check(1026)
}
#[test]
fn suite_1027() {
    check(1027)
}
#[test]
fn suite_1028() {
    check(1028)
}
#[test]
fn suite_1029() {
    check(1029)
}
#[test]
fn suite_1030() {
    check(1030)
}
#[test]
fn suite_1031() {
    check(1031)
}
#[test]
fn suite_1032() {
    check(1032)
}
#[test]
fn suite_1033() {
    check(1033)
}
#[test]
fn suite_1034() {
    check(1034)
}
#[test]
fn suite_1035() {
    check(1035)
}
#[test]
fn suite_1036() {
    check(1036)
}
#[test]
fn suite_1037() {
    check(1037)
}
#[test]
fn suite_1038() {
    check(1038)
}
#[test]
fn suite_1039() {
    check(1039)
}
#[test]
fn suite_1040() {
    check(1040)
}
#[test]
fn suite_1041() {
    check(1041)
}
#[test]
fn suite_1042() {
    check(1042)
}
#[test]
fn suite_1043() {
    check(1043)
}
#[test]
fn suite_1044() {
    check(1044)
}
#[test]
fn suite_1045() {
    check(1045)
}
#[test]
fn suite_1046() {
    check(1046)
}
#[test]
fn suite_1047() {
    check(1047)
}
#[test]
fn suite_1048() {
    check(1048)
}
#[test]
fn suite_1049() {
    check(1049)
}
#[test]
fn suite_1050() {
    check(1050)
}
#[test]
fn suite_1051() {
    check(1051)
}
#[test]
fn suite_1052() {
    check(1052)
}
#[test]
fn suite_1053() {
    check(1053)
}
#[test]
fn suite_1054() {
    check(1054)
}
#[test]
fn suite_1055() {
    check(1055)
}
#[test]
fn suite_1056() {
    check(1056)
}
#[test]
fn suite_1057() {
    check(1057)
}
#[test]
fn suite_1058() {
    check(1058)
}
#[test]
fn suite_1059() {
    check(1059)
}
#[test]
fn suite_1060() {
    check(1060)
}
#[test]
fn suite_1061() {
    check(1061)
}
#[test]
fn suite_1062() {
    check(1062)
}
#[test]
fn suite_1063() {
    check(1063)
}
#[test]
fn suite_1064() {
    check(1064)
}
#[test]
fn suite_1065() {
    check(1065)
}
#[test]
fn suite_1066() {
    check(1066)
}
#[test]
fn suite_1067() {
    check(1067)
}
#[test]
fn suite_1068() {
    check(1068)
}
#[test]
fn suite_1069() {
    check(1069)
}
#[test]
fn suite_1070() {
    check(1070)
}
#[test]
fn suite_1071() {
    check(1071)
}
#[test]
fn suite_1072() {
    check(1072)
}
#[test]
fn suite_1073() {
    check(1073)
}
#[test]
fn suite_1074() {
    check(1074)
}
#[test]
fn suite_1075() {
    check(1075)
}
#[test]
fn suite_1076() {
    check(1076)
}
#[test]
fn suite_1077() {
    check(1077)
}
#[test]
fn suite_1078() {
    check(1078)
}
#[test]
fn suite_1079() {
    check(1079)
}
#[test]
fn suite_1080() {
    check(1080)
}
#[test]
fn suite_1081() {
    check(1081)
}
#[test]
fn suite_1082() {
    check(1082)
}
#[test]
fn suite_1083() {
    check(1083)
}
#[test]
fn suite_1084() {
    check(1084)
}
#[test]
fn suite_1085() {
    check(1085)
}
#[test]
fn suite_1086() {
    check(1086)
}
#[test]
fn suite_1087() {
    check(1087)
}
#[test]
fn suite_1088() {
    check(1088)
}
#[test]
fn suite_1089() {
    check(1089)
}
#[test]
fn suite_1090() {
    check(1090)
}
#[test]
fn suite_1091() {
    check(1091)
}
#[test]
fn suite_1092() {
    check(1092)
}
#[test]
fn suite_1093() {
    check(1093)
}
#[test]
fn suite_1094() {
    check(1094)
}
#[test]
fn suite_1095() {
    check(1095)
}
#[test]
fn suite_1096() {
    check(1096)
}
#[test]
fn suite_1097() {
    check(1097)
}
#[test]
fn suite_1098() {
    check(1098)
}
#[test]
fn suite_1099() {
    check(1099)
}
#[test]
fn suite_1100() {
    check(1100)
}
#[test]
fn suite_1101() {
    check(1101)
}
#[test]
fn suite_1102() {
    check(1102)
}
#[test]
fn suite_1103() {
    check(1103)
}
#[test]
fn suite_1104() {
    check(1104)
}
#[test]
fn suite_1105() {
    check(1105)
}
#[test]
fn suite_1106() {
    check(1106)
}
#[test]
fn suite_1107() {
    check(1107)
}
#[test]
fn suite_1108() {
    check(1108)
}
#[test]
fn suite_1109() {
    check(1109)
}
#[test]
fn suite_1110() {
    check(1110)
}
#[test]
fn suite_1111() {
    check(1111)
}
#[test]
fn suite_1112() {
    check(1112)
}
#[test]
fn suite_1113() {
    check(1113)
}
#[test]
fn suite_1114() {
    check(1114)
}
#[test]
fn suite_1115() {
    check(1115)
}
#[test]
fn suite_1116() {
    check(1116)
}
#[test]
fn suite_1117() {
    check(1117)
}
#[test]
fn suite_1118() {
    check(1118)
}
#[test]
fn suite_1119() {
    check(1119)
}
#[test]
fn suite_1120() {
    check(1120)
}
#[test]
fn suite_1121() {
    check(1121)
}
#[test]
fn suite_1122() {
    check(1122)
}
#[test]
fn suite_1123() {
    check(1123)
}
#[test]
fn suite_1124() {
    check(1124)
}
#[test]
fn suite_1125() {
    check(1125)
}
#[test]
fn suite_1126() {
    check(1126)
}
#[test]
fn suite_1127() {
    check(1127)
}
#[test]
fn suite_1128() {
    check(1128)
}
#[test]
fn suite_1129() {
    check(1129)
}
#[test]
fn suite_1130() {
    check(1130)
}
#[test]
fn suite_1131() {
    check(1131)
}
#[test]
fn suite_1132() {
    check(1132)
}
#[test]
fn suite_1133() {
    check(1133)
}
#[test]
fn suite_1134() {
    check(1134)
}
#[test]
fn suite_1135() {
    check(1135)
}
#[test]
fn suite_1136() {
    check(1136)
}
#[test]
fn suite_1137() {
    check(1137)
}
#[test]
fn suite_1138() {
    check(1138)
}
#[test]
fn suite_1139() {
    check(1139)
}
#[test]
fn suite_1140() {
    check(1140)
}
#[test]
fn suite_1141() {
    check(1141)
}
#[test]
fn suite_1142() {
    check(1142)
}
#[test]
fn suite_1143() {
    check(1143)
}
#[test]
fn suite_1144() {
    check(1144)
}
#[test]
fn suite_1145() {
    check(1145)
}
#[test]
fn suite_1146() {
    check(1146)
}
#[test]
fn suite_1147() {
    check(1147)
}
#[test]
fn suite_1148() {
    check(1148)
}
#[test]
fn suite_1149() {
    check(1149)
}
#[test]
fn suite_1150() {
    check(1150)
}
#[test]
fn suite_1151() {
    check(1151)
}
#[test]
fn suite_1152() {
    check(1152)
}
#[test]
fn suite_1153() {
    check(1153)
}
#[test]
fn suite_1154() {
    check(1154)
}
#[test]
fn suite_1155() {
    check(1155)
}
#[test]
fn suite_1156() {
    check(1156)
}
#[test]
fn suite_1157() {
    check(1157)
}
#[test]
fn suite_1158() {
    check(1158)
}
#[test]
fn suite_1159() {
    check(1159)
}
#[test]
fn suite_1160() {
    check(1160)
}
#[test]
fn suite_1161() {
    check(1161)
}
#[test]
fn suite_1162() {
    check(1162)
}
#[test]
fn suite_1163() {
    check(1163)
}
#[test]
fn suite_1164() {
    check(1164)
}
#[test]
fn suite_1165() {
    check(1165)
}
#[test]
fn suite_1166() {
    check(1166)
}
#[test]
fn suite_1167() {
    check(1167)
}
#[test]
fn suite_1168() {
    check(1168)
}
#[test]
fn suite_1169() {
    check(1169)
}
#[test]
fn suite_1170() {
    check(1170)
}
#[test]
fn suite_1171() {
    check(1171)
}
#[test]
fn suite_1172() {
    check(1172)
}
#[test]
fn suite_1173() {
    check(1173)
}
#[test]
fn suite_1174() {
    check(1174)
}
#[test]
fn suite_1175() {
    check(1175)
}
#[test]
fn suite_1176() {
    check(1176)
}
#[test]
fn suite_1177() {
    check(1177)
}
#[test]
fn suite_1178() {
    check(1178)
}
#[test]
fn suite_1179() {
    check(1179)
}
#[test]
fn suite_1180() {
    check(1180)
}
#[test]
fn suite_1181() {
    check(1181)
}
#[test]
fn suite_1182() {
    check(1182)
}
#[test]
fn suite_1183() {
    check(1183)
}
#[test]
fn suite_1184() {
    check(1184)
}
#[test]
fn suite_1185() {
    check(1185)
}
#[test]
fn suite_1186() {
    check(1186)
}
#[test]
fn suite_1187() {
    check(1187)
}
#[test]
fn suite_1188() {
    check(1188)
}
#[test]
fn suite_1189() {
    check(1189)
}
#[test]
fn suite_1190() {
    check(1190)
}
#[test]
fn suite_1191() {
    check(1191)
}
#[test]
fn suite_1192() {
    check(1192)
}
#[test]
fn suite_1193() {
    check(1193)
}
#[test]
fn suite_1194() {
    check(1194)
}
#[test]
fn suite_1195() {
    check(1195)
}
#[test]
fn suite_1196() {
    check(1196)
}
#[test]
fn suite_1197() {
    check(1197)
}
#[test]
fn suite_1198() {
    check(1198)
}
#[test]
fn suite_1199() {
    check(1199)
}
#[test]
fn suite_1200() {
    check(1200)
}
#[test]
fn suite_1201() {
    check(1201)
}
#[test]
fn suite_1202() {
    check(1202)
}
#[test]
fn suite_1203() {
    check(1203)
}
#[test]
fn suite_1204() {
    check(1204)
}
#[test]
fn suite_1205() {
    check(1205)
}
#[test]
fn suite_1206() {
    check(1206)
}
#[test]
fn suite_1207() {
    check(1207)
}
#[test]
fn suite_1208() {
    check(1208)
}
#[test]
fn suite_1209() {
    check(1209)
}
#[test]
fn suite_1210() {
    check(1210)
}
#[test]
fn suite_1211() {
    check(1211)
}
#[test]
fn suite_1212() {
    check(1212)
}
#[test]
fn suite_1213() {
    check(1213)
}
#[test]
fn suite_1214() {
    check(1214)
}
#[test]
fn suite_1215() {
    check(1215)
}
#[test]
fn suite_1216() {
    check(1216)
}
#[test]
fn suite_1217() {
    check(1217)
}
#[test]
fn suite_1218() {
    check(1218)
}
#[test]
fn suite_1219() {
    check(1219)
}
#[test]
fn suite_1220() {
    check(1220)
}
#[test]
fn suite_1221() {
    check(1221)
}
#[test]
fn suite_1222() {
    check(1222)
}
#[test]
fn suite_1223() {
    check(1223)
}
#[test]
fn suite_1224() {
    check(1224)
}
#[test]
fn suite_1225() {
    check(1225)
}
#[test]
fn suite_1226() {
    check(1226)
}
#[test]
fn suite_1227() {
    check(1227)
}
#[test]
fn suite_1228() {
    check(1228)
}
#[test]
fn suite_1229() {
    check(1229)
}
#[test]
fn suite_1230() {
    check(1230)
}
#[test]
fn suite_1231() {
    check(1231)
}
#[test]
fn suite_1232() {
    check(1232)
}
#[test]
fn suite_1233() {
    check(1233)
}
#[test]
fn suite_1234() {
    check(1234)
}
#[test]
fn suite_1235() {
    check(1235)
}
#[test]
fn suite_1236() {
    check(1236)
}
#[test]
fn suite_1237() {
    check(1237)
}
#[test]
fn suite_1238() {
    check(1238)
}
#[test]
fn suite_1239() {
    check(1239)
}
#[test]
fn suite_1240() {
    check(1240)
}
#[test]
fn suite_1241() {
    check(1241)
}
#[test]
fn suite_1242() {
    check(1242)
}
#[test]
fn suite_1243() {
    check(1243)
}
#[test]
fn suite_1244() {
    check(1244)
}
#[test]
fn suite_1245() {
    check(1245)
}
#[test]
fn suite_1246() {
    check(1246)
}
#[test]
fn suite_1247() {
    check(1247)
}
#[test]
fn suite_1248() {
    check(1248)
}
#[test]
fn suite_1249() {
    check(1249)
}
#[test]
fn suite_1250() {
    check(1250)
}
#[test]
fn suite_1251() {
    check(1251)
}
#[test]
fn suite_1252() {
    check(1252)
}
#[test]
fn suite_1253() {
    check(1253)
}
#[test]
fn suite_1254() {
    check(1254)
}
#[test]
fn suite_1255() {
    check(1255)
}
#[test]
fn suite_1256() {
    check(1256)
}
#[test]
fn suite_1257() {
    check(1257)
}
#[test]
fn suite_1258() {
    check(1258)
}
#[test]
fn suite_1259() {
    check(1259)
}
#[test]
fn suite_1260() {
    check(1260)
}
#[test]
fn suite_1261() {
    check(1261)
}
#[test]
fn suite_1262() {
    check(1262)
}
#[test]
fn suite_1263() {
    check(1263)
}
#[test]
fn suite_1264() {
    check(1264)
}
#[test]
fn suite_1265() {
    check(1265)
}
#[test]
fn suite_1266() {
    check(1266)
}
#[test]
fn suite_1267() {
    check(1267)
}
#[test]
fn suite_1268() {
    check(1268)
}
#[test]
fn suite_1269() {
    check(1269)
}
#[test]
fn suite_1270() {
    check(1270)
}
#[test]
fn suite_1271() {
    check(1271)
}
#[test]
fn suite_1272() {
    check(1272)
}
#[test]
fn suite_1273() {
    check(1273)
}
#[test]
fn suite_1274() {
    check(1274)
}
#[test]
fn suite_1275() {
    check(1275)
}
#[test]
fn suite_1276() {
    check(1276)
}
#[test]
fn suite_1277() {
    check(1277)
}
#[test]
fn suite_1278() {
    check(1278)
}
#[test]
fn suite_1279() {
    check(1279)
}
#[test]
fn suite_1280() {
    check(1280)
}
#[test]
fn suite_1281() {
    check(1281)
}
#[test]
fn suite_1282() {
    check(1282)
}
#[test]
fn suite_1283() {
    check(1283)
}
#[test]
fn suite_1284() {
    check(1284)
}
#[test]
fn suite_1285() {
    check(1285)
}
#[test]
fn suite_1286() {
    check(1286)
}
#[test]
fn suite_1287() {
    check(1287)
}
#[test]
fn suite_1288() {
    check(1288)
}
#[test]
fn suite_1289() {
    check(1289)
}
#[test]
fn suite_1290() {
    check(1290)
}
#[test]
fn suite_1291() {
    check(1291)
}
#[test]
fn suite_1292() {
    check(1292)
}
#[test]
fn suite_1293() {
    check(1293)
}
#[test]
fn suite_1294() {
    check(1294)
}
#[test]
fn suite_1295() {
    check(1295)
}
#[test]
fn suite_1296() {
    check(1296)
}
#[test]
fn suite_1297() {
    check(1297)
}
#[test]
fn suite_1298() {
    check(1298)
}
#[test]
fn suite_1299() {
    check(1299)
}
#[test]
fn suite_1300() {
    check(1300)
}
#[test]
fn suite_1301() {
    check(1301)
}
#[test]
fn suite_1302() {
    check(1302)
}
#[test]
fn suite_1303() {
    check(1303)
}
#[test]
fn suite_1304() {
    check(1304)
}
#[test]
fn suite_1305() {
    check(1305)
}
#[test]
fn suite_1306() {
    check(1306)
}
#[test]
fn suite_1307() {
    check(1307)
}
#[test]
fn suite_1308() {
    check(1308)
}
#[test]
fn suite_1309() {
    check(1309)
}
#[test]
fn suite_1310() {
    check(1310)
}
#[test]
fn suite_1311() {
    check(1311)
}
#[test]
fn suite_1312() {
    check(1312)
}
#[test]
fn suite_1313() {
    check(1313)
}
#[test]
fn suite_1314() {
    check(1314)
}
#[test]
fn suite_1315() {
    check(1315)
}
#[test]
fn suite_1316() {
    check(1316)
}
#[test]
fn suite_1317() {
    check(1317)
}
#[test]
fn suite_1318() {
    check(1318)
}
#[test]
fn suite_1319() {
    check(1319)
}
#[test]
fn suite_1320() {
    check(1320)
}
#[test]
fn suite_1321() {
    check(1321)
}
#[test]
fn suite_1322() {
    check(1322)
}
#[test]
fn suite_1323() {
    check(1323)
}
#[test]
fn suite_1324() {
    check(1324)
}
#[test]
fn suite_1325() {
    check(1325)
}
#[test]
fn suite_1326() {
    check(1326)
}
#[test]
fn suite_1327() {
    check(1327)
}
#[test]
fn suite_1328() {
    check(1328)
}
#[test]
fn suite_1329() {
    check(1329)
}
#[test]
fn suite_1330() {
    check(1330)
}
#[test]
fn suite_1331() {
    check(1331)
}
#[test]
fn suite_1332() {
    check(1332)
}
#[test]
fn suite_1333() {
    check(1333)
}
#[test]
fn suite_1334() {
    check(1334)
}
#[test]
fn suite_1335() {
    check(1335)
}
#[test]
fn suite_1336() {
    check(1336)
}
#[test]
fn suite_1337() {
    check(1337)
}
#[test]
fn suite_1338() {
    check(1338)
}
#[test]
fn suite_1339() {
    check(1339)
}
#[test]
fn suite_1340() {
    check(1340)
}
#[test]
fn suite_1341() {
    check(1341)
}
#[test]
fn suite_1342() {
    check(1342)
}
#[test]
fn suite_1343() {
    check(1343)
}
#[test]
fn suite_1344() {
    check(1344)
}
#[test]
fn suite_1345() {
    check(1345)
}
#[test]
fn suite_1346() {
    check(1346)
}
#[test]
fn suite_1347() {
    check(1347)
}
#[test]
fn suite_1348() {
    check(1348)
}
#[test]
fn suite_1349() {
    check(1349)
}
#[test]
fn suite_1350() {
    check(1350)
}
#[test]
fn suite_1351() {
    check(1351)
}
#[test]
fn suite_1352() {
    check(1352)
}
#[test]
fn suite_1353() {
    check(1353)
}
#[test]
fn suite_1354() {
    check(1354)
}
#[test]
fn suite_1355() {
    check(1355)
}
#[test]
fn suite_1356() {
    check(1356)
}
#[test]
fn suite_1357() {
    check(1357)
}
#[test]
fn suite_1358() {
    check(1358)
}
#[test]
fn suite_1359() {
    check(1359)
}
#[test]
fn suite_1360() {
    check(1360)
}
#[test]
fn suite_1361() {
    check(1361)
}
#[test]
fn suite_1362() {
    check(1362)
}
#[test]
fn suite_1363() {
    check(1363)
}
#[test]
fn suite_1364() {
    check(1364)
}
#[test]
fn suite_1365() {
    check(1365)
}
#[test]
fn suite_1366() {
    check(1366)
}
#[test]
fn suite_1367() {
    check(1367)
}
#[test]
fn suite_1368() {
    check(1368)
}
#[test]
fn suite_1369() {
    check(1369)
}
#[test]
fn suite_1370() {
    check(1370)
}
#[test]
fn suite_1371() {
    check(1371)
}
#[test]
fn suite_1372() {
    check(1372)
}
#[test]
fn suite_1373() {
    check(1373)
}
#[test]
fn suite_1374() {
    check(1374)
}
#[test]
fn suite_1375() {
    check(1375)
}
#[test]
fn suite_1376() {
    check(1376)
}
#[test]
fn suite_1377() {
    check(1377)
}
#[test]
fn suite_1378() {
    check(1378)
}
#[test]
fn suite_1379() {
    check(1379)
}
#[test]
fn suite_1380() {
    check(1380)
}
#[test]
fn suite_1381() {
    check(1381)
}
#[test]
fn suite_1382() {
    check(1382)
}
#[test]
fn suite_1383() {
    check(1383)
}
#[test]
fn suite_1384() {
    check(1384)
}
#[test]
fn suite_1385() {
    check(1385)
}
#[test]
fn suite_1386() {
    check(1386)
}
#[test]
fn suite_1387() {
    check(1387)
}
#[test]
fn suite_1388() {
    check(1388)
}
#[test]
fn suite_1389() {
    check(1389)
}
#[test]
fn suite_1390() {
    check(1390)
}
#[test]
fn suite_1391() {
    check(1391)
}
#[test]
fn suite_1392() {
    check(1392)
}
#[test]
fn suite_1393() {
    check(1393)
}
#[test]
fn suite_1394() {
    check(1394)
}
#[test]
fn suite_1395() {
    check(1395)
}
#[test]
fn suite_1396() {
    check(1396)
}
#[test]
fn suite_1397() {
    check(1397)
}
#[test]
fn suite_1398() {
    check(1398)
}
#[test]
fn suite_1399() {
    check(1399)
}
#[test]
fn suite_1400() {
    check(1400)
}
#[test]
fn suite_1401() {
    check(1401)
}
#[test]
fn suite_1402() {
    check(1402)
}
#[test]
fn suite_1403() {
    check(1403)
}
#[test]
fn suite_1404() {
    check(1404)
}
#[test]
fn suite_1405() {
    check(1405)
}
#[test]
fn suite_1406() {
    check(1406)
}
#[test]
fn suite_1407() {
    check(1407)
}
#[test]
fn suite_1408() {
    check(1408)
}
#[test]
fn suite_1409() {
    check(1409)
}
#[test]
fn suite_1410() {
    check(1410)
}
#[test]
fn suite_1411() {
    check(1411)
}
#[test]
fn suite_1412() {
    check(1412)
}
#[test]
fn suite_1413() {
    check(1413)
}
#[test]
fn suite_1414() {
    check(1414)
}
#[test]
fn suite_1415() {
    check(1415)
}
#[test]
fn suite_1416() {
    check(1416)
}
#[test]
fn suite_1417() {
    check(1417)
}
#[test]
fn suite_1418() {
    check(1418)
}
#[test]
fn suite_1419() {
    check(1419)
}
#[test]
fn suite_1420() {
    check(1420)
}
#[test]
fn suite_1421() {
    check(1421)
}
#[test]
fn suite_1422() {
    check(1422)
}
#[test]
fn suite_1423() {
    check(1423)
}
#[test]
fn suite_1424() {
    check(1424)
}
#[test]
fn suite_1425() {
    check(1425)
}
#[test]
fn suite_1426() {
    check(1426)
}
#[test]
fn suite_1427() {
    check(1427)
}
#[test]
fn suite_1428() {
    check(1428)
}
#[test]
fn suite_1429() {
    check(1429)
}
#[test]
fn suite_1430() {
    check(1430)
}
#[test]
fn suite_1431() {
    check(1431)
}
#[test]
fn suite_1432() {
    check(1432)
}
#[test]
fn suite_1433() {
    check(1433)
}
#[test]
fn suite_1434() {
    check(1434)
}
#[test]
fn suite_1435() {
    check(1435)
}
#[test]
fn suite_1436() {
    check(1436)
}
#[test]
fn suite_1437() {
    check(1437)
}
#[test]
fn suite_1438() {
    check(1438)
}
#[test]
fn suite_1439() {
    check(1439)
}
#[test]
fn suite_1440() {
    check(1440)
}
#[test]
fn suite_1441() {
    check(1441)
}
#[test]
fn suite_1442() {
    check(1442)
}
#[test]
fn suite_1443() {
    check(1443)
}
#[test]
fn suite_1444() {
    check(1444)
}
#[test]
fn suite_1445() {
    check(1445)
}
#[test]
fn suite_1446() {
    check(1446)
}
#[test]
fn suite_1447() {
    check(1447)
}
#[test]
fn suite_1448() {
    check(1448)
}
#[test]
fn suite_1449() {
    check(1449)
}
#[test]
fn suite_1450() {
    check(1450)
}
#[test]
fn suite_1451() {
    check(1451)
}
#[test]
fn suite_1452() {
    check(1452)
}
#[test]
fn suite_1453() {
    check(1453)
}
#[test]
fn suite_1454() {
    check(1454)
}
#[test]
fn suite_1455() {
    check(1455)
}
#[test]
fn suite_1456() {
    check(1456)
}
#[test]
fn suite_1457() {
    check(1457)
}
#[test]
fn suite_1458() {
    check(1458)
}
#[test]
fn suite_1459() {
    check(1459)
}
#[test]
fn suite_1460() {
    check(1460)
}
#[test]
fn suite_1461() {
    check(1461)
}
#[test]
fn suite_1462() {
    check(1462)
}
#[test]
fn suite_1463() {
    check(1463)
}
#[test]
fn suite_1464() {
    check(1464)
}
#[test]
fn suite_1465() {
    check(1465)
}
#[test]
fn suite_1466() {
    check(1466)
}
#[test]
fn suite_1467() {
    check(1467)
}
#[test]
fn suite_1468() {
    check(1468)
}
#[test]
fn suite_1469() {
    check(1469)
}
#[test]
fn suite_1470() {
    check(1470)
}
#[test]
fn suite_1471() {
    check(1471)
}
#[test]
fn suite_1472() {
    check(1472)
}
#[test]
fn suite_1473() {
    check(1473)
}
#[test]
fn suite_1474() {
    check(1474)
}
#[test]
fn suite_1475() {
    check(1475)
}
#[test]
fn suite_1476() {
    check(1476)
}
#[test]
fn suite_1477() {
    check(1477)
}
#[test]
fn suite_1478() {
    check(1478)
}
#[test]
fn suite_1479() {
    check(1479)
}
#[test]
fn suite_1480() {
    check(1480)
}
#[test]
fn suite_1481() {
    check(1481)
}
#[test]
fn suite_1482() {
    check(1482)
}
#[test]
fn suite_1483() {
    check(1483)
}
#[test]
fn suite_1484() {
    check(1484)
}
#[test]
fn suite_1485() {
    check(1485)
}
#[test]
fn suite_1486() {
    check(1486)
}
#[test]
fn suite_1487() {
    check(1487)
}
#[test]
fn suite_1488() {
    check(1488)
}
#[test]
fn suite_1489() {
    check(1489)
}
#[test]
fn suite_1490() {
    check(1490)
}
#[test]
fn suite_1491() {
    check(1491)
}
#[test]
fn suite_1492() {
    check(1492)
}
#[test]
fn suite_1493() {
    check(1493)
}
#[test]
fn suite_1494() {
    check(1494)
}
#[test]
fn suite_1495() {
    check(1495)
}
#[test]
fn suite_1496() {
    check(1496)
}
#[test]
fn suite_1497() {
    check(1497)
}
#[test]
fn suite_1498() {
    check(1498)
}
#[test]
fn suite_1499() {
    check(1499)
}
#[test]
fn suite_1500() {
    check(1500)
}
#[test]
fn suite_1501() {
    check(1501)
}
#[test]
fn suite_1502() {
    check(1502)
}
#[test]
fn suite_1503() {
    check(1503)
}
#[test]
fn suite_1504() {
    check(1504)
}
#[test]
fn suite_1505() {
    check(1505)
}
#[test]
fn suite_1506() {
    check(1506)
}
#[test]
fn suite_1507() {
    check(1507)
}
#[test]
fn suite_1508() {
    check(1508)
}
#[test]
fn suite_1509() {
    check(1509)
}
#[test]
fn suite_1510() {
    check(1510)
}
#[test]
fn suite_1511() {
    check(1511)
}
#[test]
fn suite_1512() {
    check(1512)
}
#[test]
fn suite_1513() {
    check(1513)
}
#[test]
fn suite_1514() {
    check(1514)
}
#[test]
fn suite_1515() {
    check(1515)
}
#[test]
fn suite_1516() {
    check(1516)
}
#[test]
fn suite_1517() {
    check(1517)
}
#[test]
fn suite_1518() {
    check(1518)
}
#[test]
fn suite_1519() {
    check(1519)
}
#[test]
fn suite_1520() {
    check(1520)
}
#[test]
fn suite_1521() {
    check(1521)
}
#[test]
fn suite_1522() {
    check(1522)
}
#[test]
fn suite_1523() {
    check(1523)
}
#[test]
fn suite_1524() {
    check(1524)
}
#[test]
fn suite_1525() {
    check(1525)
}
#[test]
fn suite_1526() {
    check(1526)
}
#[test]
fn suite_1527() {
    check(1527)
}
#[test]
fn suite_1528() {
    check(1528)
}
#[test]
fn suite_1529() {
    check(1529)
}
#[test]
fn suite_1530() {
    check(1530)
}
#[test]
fn suite_1531() {
    check(1531)
}
#[test]
fn suite_1532() {
    check(1532)
}
#[test]
fn suite_1533() {
    check(1533)
}
#[test]
fn suite_1534() {
    check(1534)
}
#[test]
fn suite_1535() {
    check(1535)
}
#[test]
fn suite_1536() {
    check(1536)
}
#[test]
fn suite_1537() {
    check(1537)
}
#[test]
fn suite_1538() {
    check(1538)
}
#[test]
fn suite_1539() {
    check(1539)
}
#[test]
fn suite_1540() {
    check(1540)
}
#[test]
fn suite_1541() {
    check(1541)
}
#[test]
fn suite_1542() {
    check(1542)
}
#[test]
fn suite_1543() {
    check(1543)
}
#[test]
fn suite_1544() {
    check(1544)
}
#[test]
fn suite_1545() {
    check(1545)
}
#[test]
fn suite_1546() {
    check(1546)
}
#[test]
fn suite_1547() {
    check(1547)
}
#[test]
fn suite_1548() {
    check(1548)
}
#[test]
fn suite_1549() {
    check(1549)
}
#[test]
fn suite_1550() {
    check(1550)
}
#[test]
fn suite_1551() {
    check(1551)
}
#[test]
fn suite_1552() {
    check(1552)
}
#[test]
fn suite_1553() {
    check(1553)
}
#[test]
fn suite_1554() {
    check(1554)
}
#[test]
fn suite_1555() {
    check(1555)
}
#[test]
fn suite_1556() {
    check(1556)
}
#[test]
fn suite_1557() {
    check(1557)
}
#[test]
fn suite_1558() {
    check(1558)
}
#[test]
fn suite_1559() {
    check(1559)
}
#[test]
fn suite_1560() {
    check(1560)
}
#[test]
fn suite_1561() {
    check(1561)
}
#[test]
fn suite_1562() {
    check(1562)
}
#[test]
fn suite_1563() {
    check(1563)
}
#[test]
fn suite_1564() {
    check(1564)
}
#[test]
fn suite_1565() {
    check(1565)
}
#[test]
fn suite_1566() {
    check(1566)
}
#[test]
fn suite_1567() {
    check(1567)
}
#[test]
fn suite_1568() {
    check(1568)
}
#[test]
fn suite_1569() {
    check(1569)
}
#[test]
fn suite_1570() {
    check(1570)
}
#[test]
fn suite_1571() {
    check(1571)
}
#[test]
fn suite_1572() {
    check(1572)
}
#[test]
fn suite_1573() {
    check(1573)
}
#[test]
fn suite_1574() {
    check(1574)
}
#[test]
fn suite_1575() {
    check(1575)
}
#[test]
fn suite_1576() {
    check(1576)
}
#[test]
fn suite_1577() {
    check(1577)
}
#[test]
fn suite_1578() {
    check(1578)
}
#[test]
fn suite_1579() {
    check(1579)
}
#[test]
fn suite_1580() {
    check(1580)
}
#[test]
fn suite_1581() {
    check(1581)
}
#[test]
fn suite_1582() {
    check(1582)
}
#[test]
fn suite_1583() {
    check(1583)
}
#[test]
fn suite_1584() {
    check(1584)
}
#[test]
fn suite_1585() {
    check(1585)
}
#[test]
fn suite_1586() {
    check(1586)
}
#[test]
fn suite_1587() {
    check(1587)
}
#[test]
fn suite_1588() {
    check(1588)
}
#[test]
fn suite_1589() {
    check(1589)
}
#[test]
fn suite_1590() {
    check(1590)
}
#[test]
fn suite_1591() {
    check(1591)
}
#[test]
fn suite_1592() {
    check(1592)
}
#[test]
fn suite_1593() {
    check(1593)
}
#[test]
fn suite_1594() {
    check(1594)
}
#[test]
fn suite_1595() {
    check(1595)
}
#[test]
fn suite_1596() {
    check(1596)
}
#[test]
fn suite_1597() {
    check(1597)
}
#[test]
fn suite_1598() {
    check(1598)
}
#[test]
fn suite_1599() {
    check(1599)
}
#[test]
fn suite_1600() {
    check(1600)
}
#[test]
fn suite_1601() {
    check(1601)
}
#[test]
fn suite_1602() {
    check(1602)
}
#[test]
fn suite_1603() {
    check(1603)
}
#[test]
fn suite_1604() {
    check(1604)
}
#[test]
fn suite_1605() {
    check(1605)
}
#[test]
fn suite_1606() {
    check(1606)
}
#[test]
fn suite_1607() {
    check(1607)
}
#[test]
fn suite_1608() {
    check(1608)
}
#[test]
fn suite_1609() {
    check(1609)
}
#[test]
fn suite_1610() {
    check(1610)
}
#[test]
fn suite_1611() {
    check(1611)
}
#[test]
fn suite_1612() {
    check(1612)
}
#[test]
fn suite_1613() {
    check(1613)
}
#[test]
fn suite_1614() {
    check(1614)
}
#[test]
fn suite_1615() {
    check(1615)
}
#[test]
fn suite_1616() {
    check(1616)
}
#[test]
fn suite_1617() {
    check(1617)
}
#[test]
fn suite_1618() {
    check(1618)
}
#[test]
fn suite_1619() {
    check(1619)
}
#[test]
fn suite_1620() {
    check(1620)
}
#[test]
fn suite_1621() {
    check(1621)
}
#[test]
fn suite_1622() {
    check(1622)
}
#[test]
fn suite_1623() {
    check(1623)
}
#[test]
fn suite_1624() {
    check(1624)
}
#[test]
fn suite_1625() {
    check(1625)
}
#[test]
fn suite_1626() {
    check(1626)
}
#[test]
fn suite_1627() {
    check(1627)
}
#[test]
fn suite_1628() {
    check(1628)
}
#[test]
fn suite_1629() {
    check(1629)
}
#[test]
fn suite_1630() {
    check(1630)
}
#[test]
fn suite_1631() {
    check(1631)
}
#[test]
fn suite_1632() {
    check(1632)
}
#[test]
fn suite_1633() {
    check(1633)
}
#[test]
fn suite_1634() {
    check(1634)
}
#[test]
fn suite_1635() {
    check(1635)
}
#[test]
fn suite_1636() {
    check(1636)
}
#[test]
fn suite_1637() {
    check(1637)
}
#[test]
fn suite_1638() {
    check(1638)
}
#[test]
fn suite_1639() {
    check(1639)
}
#[test]
fn suite_1640() {
    check(1640)
}
#[test]
fn suite_1641() {
    check(1641)
}
#[test]
fn suite_1642() {
    check(1642)
}
#[test]
fn suite_1643() {
    check(1643)
}
#[test]
fn suite_1644() {
    check(1644)
}
#[test]
fn suite_1645() {
    check(1645)
}
#[test]
fn suite_1646() {
    check(1646)
}
#[test]
fn suite_1647() {
    check(1647)
}
#[test]
fn suite_1648() {
    check(1648)
}
#[test]
fn suite_1649() {
    check(1649)
}
#[test]
fn suite_1650() {
    check(1650)
}
#[test]
fn suite_1651() {
    check(1651)
}
#[test]
fn suite_1652() {
    check(1652)
}
#[test]
fn suite_1653() {
    check(1653)
}
#[test]
fn suite_1654() {
    check(1654)
}
#[test]
fn suite_1655() {
    check(1655)
}
#[test]
fn suite_1656() {
    check(1656)
}
#[test]
fn suite_1657() {
    check(1657)
}
#[test]
fn suite_1658() {
    check(1658)
}
#[test]
fn suite_1659() {
    check(1659)
}
#[test]
fn suite_1660() {
    check(1660)
}
#[test]
fn suite_1661() {
    check(1661)
}
#[test]
fn suite_1662() {
    check(1662)
}
#[test]
fn suite_1663() {
    check(1663)
}
#[test]
fn suite_1664() {
    check(1664)
}
#[test]
fn suite_1665() {
    check(1665)
}
#[test]
fn suite_1666() {
    check(1666)
}
#[test]
fn suite_1667() {
    check(1667)
}
#[test]
fn suite_1668() {
    check(1668)
}
#[test]
fn suite_1669() {
    check(1669)
}
#[test]
fn suite_1670() {
    check(1670)
}
#[test]
fn suite_1671() {
    check(1671)
}
#[test]
fn suite_1672() {
    check(1672)
}
#[test]
fn suite_1673() {
    check(1673)
}
#[test]
fn suite_1674() {
    check(1674)
}
#[test]
fn suite_1675() {
    check(1675)
}
#[test]
fn suite_1676() {
    check(1676)
}
#[test]
fn suite_1677() {
    check(1677)
}
#[test]
fn suite_1678() {
    check(1678)
}
#[test]
fn suite_1679() {
    check(1679)
}
#[test]
fn suite_1680() {
    check(1680)
}
#[test]
fn suite_1681() {
    check(1681)
}
#[test]
fn suite_1682() {
    check(1682)
}
#[test]
fn suite_1683() {
    check(1683)
}
#[test]
fn suite_1684() {
    check(1684)
}
#[test]
fn suite_1685() {
    check(1685)
}
#[test]
fn suite_1686() {
    check(1686)
}
#[test]
fn suite_1687() {
    check(1687)
}
#[test]
fn suite_1688() {
    check(1688)
}
#[test]
fn suite_1689() {
    check(1689)
}
#[test]
fn suite_1690() {
    check(1690)
}
#[test]
fn suite_1691() {
    check(1691)
}
#[test]
fn suite_1692() {
    check(1692)
}
#[test]
fn suite_1693() {
    check(1693)
}
#[test]
fn suite_1694() {
    check(1694)
}
#[test]
fn suite_1695() {
    check(1695)
}
#[test]
fn suite_1696() {
    check(1696)
}
#[test]
fn suite_1697() {
    check(1697)
}
#[test]
fn suite_1698() {
    check(1698)
}
#[test]
fn suite_1699() {
    check(1699)
}
#[test]
fn suite_1700() {
    check(1700)
}
#[test]
fn suite_1701() {
    check(1701)
}
#[test]
fn suite_1702() {
    check(1702)
}
#[test]
fn suite_1703() {
    check(1703)
}
#[test]
fn suite_1704() {
    check(1704)
}
#[test]
fn suite_1705() {
    check(1705)
}
#[test]
fn suite_1706() {
    check(1706)
}
#[test]
fn suite_1707() {
    check(1707)
}
#[test]
fn suite_1708() {
    check(1708)
}
#[test]
fn suite_1709() {
    check(1709)
}
#[test]
fn suite_1710() {
    check(1710)
}
#[test]
fn suite_1711() {
    check(1711)
}
#[test]
fn suite_1712() {
    check(1712)
}
#[test]
fn suite_1713() {
    check(1713)
}
#[test]
fn suite_1714() {
    check(1714)
}
#[test]
fn suite_1715() {
    check(1715)
}
#[test]
fn suite_1716() {
    check(1716)
}
#[test]
fn suite_1717() {
    check(1717)
}
#[test]
fn suite_1718() {
    check(1718)
}
#[test]
fn suite_1719() {
    check(1719)
}
#[test]
fn suite_1720() {
    check(1720)
}
#[test]
fn suite_1721() {
    check(1721)
}
#[test]
fn suite_1722() {
    check(1722)
}
#[test]
fn suite_1723() {
    check(1723)
}
#[test]
fn suite_1724() {
    check(1724)
}
#[test]
fn suite_1725() {
    check(1725)
}
#[test]
fn suite_1726() {
    check(1726)
}
#[test]
fn suite_1727() {
    check(1727)
}
#[test]
fn suite_1728() {
    check(1728)
}
#[test]
fn suite_1729() {
    check(1729)
}
#[test]
fn suite_1730() {
    check(1730)
}
#[test]
fn suite_1731() {
    check(1731)
}
#[test]
fn suite_1732() {
    check(1732)
}
#[test]
fn suite_1733() {
    check(1733)
}
#[test]
fn suite_1734() {
    check(1734)
}
#[test]
fn suite_1735() {
    check(1735)
}
#[test]
fn suite_1736() {
    check(1736)
}
#[test]
fn suite_1737() {
    check(1737)
}
#[test]
fn suite_1738() {
    check(1738)
}
#[test]
fn suite_1739() {
    check(1739)
}
#[test]
fn suite_1740() {
    check(1740)
}
#[test]
fn suite_1741() {
    check(1741)
}
#[test]
fn suite_1742() {
    check(1742)
}
#[test]
fn suite_1743() {
    check(1743)
}
#[test]
fn suite_1744() {
    check(1744)
}
#[test]
fn suite_1745() {
    check(1745)
}
#[test]
fn suite_1746() {
    check(1746)
}
#[test]
fn suite_1747() {
    check(1747)
}
#[test]
fn suite_1748() {
    check(1748)
}
#[test]
fn suite_1749() {
    check(1749)
}
#[test]
fn suite_1750() {
    check(1750)
}
#[test]
fn suite_1751() {
    check(1751)
}
#[test]
fn suite_1752() {
    check(1752)
}
#[test]
fn suite_1753() {
    check(1753)
}
#[test]
fn suite_1754() {
    check(1754)
}
#[test]
fn suite_1755() {
    check(1755)
}
#[test]
fn suite_1756() {
    check(1756)
}
#[test]
fn suite_1757() {
    check(1757)
}
#[test]
fn suite_1758() {
    check(1758)
}
#[test]
fn suite_1759() {
    check(1759)
}
#[test]
fn suite_1760() {
    check(1760)
}
#[test]
fn suite_1761() {
    check(1761)
}
#[test]
fn suite_1762() {
    check(1762)
}
#[test]
fn suite_1763() {
    check(1763)
}
#[test]
fn suite_1764() {
    check(1764)
}
#[test]
fn suite_1765() {
    check(1765)
}
#[test]
fn suite_1766() {
    check(1766)
}
#[test]
fn suite_1767() {
    check(1767)
}
#[test]
fn suite_1768() {
    check(1768)
}
#[test]
fn suite_1769() {
    check(1769)
}
#[test]
fn suite_1770() {
    check(1770)
}
#[test]
fn suite_1771() {
    check(1771)
}
#[test]
fn suite_1772() {
    check(1772)
}
#[test]
fn suite_1773() {
    check(1773)
}
#[test]
fn suite_1774() {
    check(1774)
}
#[test]
fn suite_1775() {
    check(1775)
}
#[test]
fn suite_1776() {
    check(1776)
}
#[test]
fn suite_1777() {
    check(1777)
}
#[test]
fn suite_1778() {
    check(1778)
}
#[test]
fn suite_1779() {
    check(1779)
}
#[test]
fn suite_1780() {
    check(1780)
}
#[test]
fn suite_1781() {
    check(1781)
}
#[test]
fn suite_1782() {
    check(1782)
}
#[test]
fn suite_1783() {
    check(1783)
}
#[test]
fn suite_1784() {
    check(1784)
}
#[test]
fn suite_1785() {
    check(1785)
}
#[test]
fn suite_1786() {
    check(1786)
}
#[test]
fn suite_1787() {
    check(1787)
}
#[test]
fn suite_1788() {
    check(1788)
}
#[test]
fn suite_1789() {
    check(1789)
}
#[test]
fn suite_1790() {
    check(1790)
}
#[test]
fn suite_1791() {
    check(1791)
}
#[test]
fn suite_1792() {
    check(1792)
}
#[test]
fn suite_1793() {
    check(1793)
}
#[test]
fn suite_1794() {
    check(1794)
}
#[test]
fn suite_1795() {
    check(1795)
}
#[test]
fn suite_1796() {
    check(1796)
}
#[test]
fn suite_1797() {
    check(1797)
}
#[test]
fn suite_1798() {
    check(1798)
}
#[test]
fn suite_1799() {
    check(1799)
}
#[test]
fn suite_1800() {
    check(1800)
}
#[test]
fn suite_1801() {
    check(1801)
}
#[test]
fn suite_1802() {
    check(1802)
}
#[test]
fn suite_1803() {
    check(1803)
}
#[test]
fn suite_1804() {
    check(1804)
}
#[test]
fn suite_1805() {
    check(1805)
}
#[test]
fn suite_1806() {
    check(1806)
}
#[test]
fn suite_1807() {
    check(1807)
}
#[test]
fn suite_1808() {
    check(1808)
}
#[test]
fn suite_1809() {
    check(1809)
}
#[test]
fn suite_1810() {
    check(1810)
}
#[test]
fn suite_1811() {
    check(1811)
}
#[test]
fn suite_1812() {
    check(1812)
}
#[test]
fn suite_1813() {
    check(1813)
}
#[test]
fn suite_1814() {
    check(1814)
}
#[test]
fn suite_1815() {
    check(1815)
}
#[test]
fn suite_1816() {
    check(1816)
}
#[test]
fn suite_1817() {
    check(1817)
}
#[test]
fn suite_1818() {
    check(1818)
}
#[test]
fn suite_1819() {
    check(1819)
}
#[test]
fn suite_1820() {
    check(1820)
}
#[test]
fn suite_1821() {
    check(1821)
}
#[test]
fn suite_1822() {
    check(1822)
}
#[test]
fn suite_1823() {
    check(1823)
}
#[test]
fn suite_1824() {
    check(1824)
}
#[test]
fn suite_1825() {
    check(1825)
}
#[test]
fn suite_1826() {
    check(1826)
}
#[test]
fn suite_1827() {
    check(1827)
}
#[test]
fn suite_1828() {
    check(1828)
}
#[test]
fn suite_1829() {
    check(1829)
}
#[test]
fn suite_1830() {
    check(1830)
}
#[test]
fn suite_1831() {
    check(1831)
}
#[test]
fn suite_1832() {
    check(1832)
}
#[test]
fn suite_1833() {
    check(1833)
}
#[test]
fn suite_1834() {
    check(1834)
}
#[test]
fn suite_1835() {
    check(1835)
}
#[test]
fn suite_1836() {
    check(1836)
}
#[test]
fn suite_1837() {
    check(1837)
}
#[test]
fn suite_1838() {
    check(1838)
}
#[test]
fn suite_1839() {
    check(1839)
}
#[test]
fn suite_1840() {
    check(1840)
}
#[test]
fn suite_1841() {
    check(1841)
}
#[test]
fn suite_1842() {
    check(1842)
}
#[test]
fn suite_1843() {
    check(1843)
}
#[test]
fn suite_1844() {
    check(1844)
}
#[test]
fn suite_1845() {
    check(1845)
}
#[test]
fn suite_1846() {
    check(1846)
}
#[test]
fn suite_1847() {
    check(1847)
}
#[test]
fn suite_1848() {
    check(1848)
}
#[test]
fn suite_1849() {
    check(1849)
}
#[test]
fn suite_1850() {
    check(1850)
}
#[test]
fn suite_1851() {
    check(1851)
}
#[test]
fn suite_1852() {
    check(1852)
}
#[test]
fn suite_1853() {
    check(1853)
}
#[test]
fn suite_1854() {
    check(1854)
}
#[test]
fn suite_1855() {
    check(1855)
}
#[test]
fn suite_1856() {
    check(1856)
}
#[test]
fn suite_1857() {
    check(1857)
}
#[test]
fn suite_1858() {
    check(1858)
}
#[test]
fn suite_1859() {
    check(1859)
}
#[test]
fn suite_1860() {
    check(1860)
}
#[test]
fn suite_1861() {
    check(1861)
}
#[test]
fn suite_1862() {
    check(1862)
}
#[test]
fn suite_1863() {
    check(1863)
}
#[test]
fn suite_1864() {
    check(1864)
}
#[test]
fn suite_1865() {
    check(1865)
}
#[test]
fn suite_1866() {
    check(1866)
}
#[test]
fn suite_1867() {
    check(1867)
}
#[test]
fn suite_1868() {
    check(1868)
}
#[test]
fn suite_1869() {
    check(1869)
}
#[test]
fn suite_1870() {
    check(1870)
}
#[test]
fn suite_1871() {
    check(1871)
}
#[test]
fn suite_1872() {
    check(1872)
}
#[test]
fn suite_1873() {
    check(1873)
}
#[test]
fn suite_1874() {
    check(1874)
}
#[test]
fn suite_1875() {
    check(1875)
}
#[test]
fn suite_1876() {
    check(1876)
}
#[test]
fn suite_1877() {
    check(1877)
}
#[test]
fn suite_1878() {
    check(1878)
}
#[test]
fn suite_1879() {
    check(1879)
}
#[test]
fn suite_1880() {
    check(1880)
}
#[test]
fn suite_1881() {
    check(1881)
}
#[test]
fn suite_1882() {
    check(1882)
}
#[test]
fn suite_1883() {
    check(1883)
}
#[test]
fn suite_1884() {
    check(1884)
}
#[test]
fn suite_1885() {
    check(1885)
}
#[test]
fn suite_1886() {
    check(1886)
}
#[test]
fn suite_1887() {
    check(1887)
}
#[test]
fn suite_1888() {
    check(1888)
}
#[test]
fn suite_1889() {
    check(1889)
}
#[test]
fn suite_1890() {
    check(1890)
}
#[test]
fn suite_1891() {
    check(1891)
}
#[test]
fn suite_1892() {
    check(1892)
}
#[test]
fn suite_1893() {
    check(1893)
}
#[test]
fn suite_1894() {
    check(1894)
}
#[test]
fn suite_1895() {
    check(1895)
}
#[test]
fn suite_1896() {
    check(1896)
}
#[test]
fn suite_1897() {
    check(1897)
}
#[test]
fn suite_1898() {
    check(1898)
}
#[test]
fn suite_1899() {
    check(1899)
}
#[test]
fn suite_1900() {
    check(1900)
}
#[test]
fn suite_1901() {
    check(1901)
}
#[test]
fn suite_1902() {
    check(1902)
}
#[test]
fn suite_1903() {
    check(1903)
}
#[test]
fn suite_1904() {
    check(1904)
}
#[test]
fn suite_1905() {
    check(1905)
}
#[test]
fn suite_1906() {
    check(1906)
}
#[test]
fn suite_1907() {
    check(1907)
}
#[test]
fn suite_1908() {
    check(1908)
}
#[test]
fn suite_1909() {
    check(1909)
}
#[test]
fn suite_1910() {
    check(1910)
}
#[test]
fn suite_1911() {
    check(1911)
}
#[test]
fn suite_1912() {
    check(1912)
}
#[test]
fn suite_1913() {
    check(1913)
}
#[test]
fn suite_1914() {
    check(1914)
}
#[test]
fn suite_1915() {
    check(1915)
}
#[test]
fn suite_1916() {
    check(1916)
}
#[test]
fn suite_1917() {
    check(1917)
}
#[test]
fn suite_1918() {
    check(1918)
}
#[test]
fn suite_1919() {
    check(1919)
}
#[test]
fn suite_1920() {
    check(1920)
}
#[test]
fn suite_1921() {
    check(1921)
}
#[test]
fn suite_1922() {
    check(1922)
}
#[test]
fn suite_1923() {
    check(1923)
}
#[test]
fn suite_1924() {
    check(1924)
}
#[test]
fn suite_1925() {
    check(1925)
}
#[test]
fn suite_1926() {
    check(1926)
}
#[test]
fn suite_1927() {
    check(1927)
}
#[test]
fn suite_1928() {
    check(1928)
}
#[test]
fn suite_1929() {
    check(1929)
}
#[test]
fn suite_1930() {
    check(1930)
}
#[test]
fn suite_1931() {
    check(1931)
}
#[test]
fn suite_1932() {
    check(1932)
}
#[test]
fn suite_1933() {
    check(1933)
}
#[test]
fn suite_1934() {
    check(1934)
}
#[test]
fn suite_1935() {
    check(1935)
}
#[test]
fn suite_1936() {
    check(1936)
}
#[test]
fn suite_1937() {
    check(1937)
}
#[test]
fn suite_1938() {
    check(1938)
}
#[test]
fn suite_1939() {
    check(1939)
}
#[test]
fn suite_1940() {
    check(1940)
}
#[test]
fn suite_1941() {
    check(1941)
}
#[test]
fn suite_1942() {
    check(1942)
}
#[test]
fn suite_1943() {
    check(1943)
}
#[test]
fn suite_1944() {
    check(1944)
}
#[test]
fn suite_1945() {
    check(1945)
}
#[test]
fn suite_1946() {
    check(1946)
}
#[test]
fn suite_1947() {
    check(1947)
}
#[test]
fn suite_1948() {
    check(1948)
}
#[test]
fn suite_1949() {
    check(1949)
}
#[test]
fn suite_1950() {
    check(1950)
}
#[test]
fn suite_1951() {
    check(1951)
}
#[test]
fn suite_1952() {
    check(1952)
}
#[test]
fn suite_1953() {
    check(1953)
}
#[test]
fn suite_1954() {
    check(1954)
}
#[test]
fn suite_1955() {
    check(1955)
}
#[test]
fn suite_1956() {
    check(1956)
}
#[test]
fn suite_1957() {
    check(1957)
}
#[test]
fn suite_1958() {
    check(1958)
}
#[test]
fn suite_1959() {
    check(1959)
}
#[test]
fn suite_1960() {
    check(1960)
}
#[test]
fn suite_1961() {
    check(1961)
}
#[test]
fn suite_1962() {
    check(1962)
}
#[test]
fn suite_1963() {
    check(1963)
}
#[test]
fn suite_1964() {
    check(1964)
}
#[test]
fn suite_1965() {
    check(1965)
}
#[test]
fn suite_1966() {
    check(1966)
}
#[test]
fn suite_1967() {
    check(1967)
}
#[test]
fn suite_1968() {
    check(1968)
}
#[test]
fn suite_1969() {
    check(1969)
}
#[test]
fn suite_1970() {
    check(1970)
}
#[test]
fn suite_1971() {
    check(1971)
}
#[test]
fn suite_1972() {
    check(1972)
}
#[test]
fn suite_1973() {
    check(1973)
}
#[test]
fn suite_1974() {
    check(1974)
}
#[test]
fn suite_1975() {
    check(1975)
}
#[test]
fn suite_1976() {
    check(1976)
}
#[test]
fn suite_1977() {
    check(1977)
}
#[test]
fn suite_1978() {
    check(1978)
}
#[test]
fn suite_1979() {
    check(1979)
}
#[test]
fn suite_1980() {
    check(1980)
}
#[test]
fn suite_1981() {
    check(1981)
}
#[test]
fn suite_1982() {
    check(1982)
}
#[test]
fn suite_1983() {
    check(1983)
}
#[test]
fn suite_1984() {
    check(1984)
}
#[test]
fn suite_1985() {
    check(1985)
}
#[test]
fn suite_1986() {
    check(1986)
}
#[test]
fn suite_1987() {
    check(1987)
}
#[test]
fn suite_1988() {
    check(1988)
}
#[test]
fn suite_1989() {
    check(1989)
}
#[test]
fn suite_1990() {
    check(1990)
}
#[test]
fn suite_1991() {
    check(1991)
}
#[test]
fn suite_1992() {
    check(1992)
}
#[test]
fn suite_1993() {
    check(1993)
}
#[test]
fn suite_1994() {
    check(1994)
}
#[test]
fn suite_1995() {
    check(1995)
}
#[test]
fn suite_1996() {
    check(1996)
}
#[test]
fn suite_1997() {
    check(1997)
}
#[test]
fn suite_1998() {
    check(1998)
}
#[test]
fn suite_1999() {
    check(1999)
}
#[test]
fn suite_2000() {
    check(2000)
}
#[test]
fn suite_2001() {
    check(2001)
}
#[test]
fn suite_2002() {
    check(2002)
}
#[test]
fn suite_2003() {
    check(2003)
}
#[test]
fn suite_2004() {
    check(2004)
}
#[test]
fn suite_2005() {
    check(2005)
}
#[test]
fn suite_2006() {
    check(2006)
}
#[test]
fn suite_2007() {
    check(2007)
}
#[test]
fn suite_2008() {
    check(2008)
}
#[test]
fn suite_2009() {
    check(2009)
}
#[test]
fn suite_2010() {
    check(2010)
}
#[test]
fn suite_2011() {
    check(2011)
}
#[test]
fn suite_2012() {
    check(2012)
}
#[test]
fn suite_2013() {
    check(2013)
}
#[test]
fn suite_2014() {
    check(2014)
}
#[test]
fn suite_2015() {
    check(2015)
}
#[test]
fn suite_2016() {
    check(2016)
}
#[test]
fn suite_2017() {
    check(2017)
}
#[test]
fn suite_2018() {
    check(2018)
}
#[test]
fn suite_2019() {
    check(2019)
}
#[test]
fn suite_2020() {
    check(2020)
}
#[test]
fn suite_2021() {
    check(2021)
}
#[test]
fn suite_2022() {
    check(2022)
}
#[test]
fn suite_2023() {
    check(2023)
}
#[test]
fn suite_2024() {
    check(2024)
}
#[test]
fn suite_2025() {
    check(2025)
}
#[test]
fn suite_2026() {
    check(2026)
}
#[test]
fn suite_2027() {
    check(2027)
}
#[test]
fn suite_2028() {
    check(2028)
}
#[test]
fn suite_2029() {
    check(2029)
}
#[test]
fn suite_2030() {
    check(2030)
}
#[test]
fn suite_2031() {
    check(2031)
}
#[test]
fn suite_2032() {
    check(2032)
}
#[test]
fn suite_2033() {
    check(2033)
}
#[test]
fn suite_2034() {
    check(2034)
}
#[test]
fn suite_2035() {
    check(2035)
}
#[test]
fn suite_2036() {
    check(2036)
}
#[test]
fn suite_2037() {
    check(2037)
}
#[test]
fn suite_2038() {
    check(2038)
}
#[test]
fn suite_2039() {
    check(2039)
}
#[test]
fn suite_2040() {
    check(2040)
}
#[test]
fn suite_2041() {
    check(2041)
}
#[test]
fn suite_2042() {
    check(2042)
}
#[test]
fn suite_2043() {
    check(2043)
}
#[test]
fn suite_2044() {
    check(2044)
}
#[test]
fn suite_2045() {
    check(2045)
}
#[test]
fn suite_2046() {
    check(2046)
}
#[test]
fn suite_2047() {
    check(2047)
}
#[test]
fn suite_2048() {
    check(2048)
}
#[test]
fn suite_2049() {
    check(2049)
}
#[test]
fn suite_2050() {
    check(2050)
}
#[test]
fn suite_2051() {
    check(2051)
}
#[test]
fn suite_2052() {
    check(2052)
}
#[test]
fn suite_2053() {
    check(2053)
}
#[test]
fn suite_2054() {
    check(2054)
}
#[test]
fn suite_2055() {
    check(2055)
}
#[test]
fn suite_2056() {
    check(2056)
}
#[test]
fn suite_2057() {
    check(2057)
}
#[test]
fn suite_2058() {
    check(2058)
}
#[test]
fn suite_2059() {
    check(2059)
}
#[test]
fn suite_2060() {
    check(2060)
}
#[test]
fn suite_2061() {
    check(2061)
}
#[test]
fn suite_2062() {
    check(2062)
}
#[test]
fn suite_2063() {
    check(2063)
}
#[test]
fn suite_2064() {
    check(2064)
}
#[test]
fn suite_2065() {
    check(2065)
}
#[test]
fn suite_2066() {
    check(2066)
}
#[test]
fn suite_2067() {
    check(2067)
}
#[test]
fn suite_2068() {
    check(2068)
}
#[test]
fn suite_2069() {
    check(2069)
}
#[test]
fn suite_2070() {
    check(2070)
}
#[test]
fn suite_2071() {
    check(2071)
}
#[test]
fn suite_2072() {
    check(2072)
}
#[test]
fn suite_2073() {
    check(2073)
}
#[test]
fn suite_2074() {
    check(2074)
}
#[test]
fn suite_2075() {
    check(2075)
}
#[test]
fn suite_2076() {
    check(2076)
}
#[test]
fn suite_2077() {
    check(2077)
}
#[test]
fn suite_2078() {
    check(2078)
}
#[test]
fn suite_2079() {
    check(2079)
}
#[test]
fn suite_2080() {
    check(2080)
}
#[test]
fn suite_2081() {
    check(2081)
}
#[test]
fn suite_2082() {
    check(2082)
}
#[test]
fn suite_2083() {
    check(2083)
}
#[test]
fn suite_2084() {
    check(2084)
}
#[test]
fn suite_2085() {
    check(2085)
}
#[test]
fn suite_2086() {
    check(2086)
}
#[test]
fn suite_2087() {
    check(2087)
}
#[test]
fn suite_2088() {
    check(2088)
}
#[test]
fn suite_2089() {
    check(2089)
}
#[test]
fn suite_2090() {
    check(2090)
}
#[test]
fn suite_2091() {
    check(2091)
}
#[test]
fn suite_2092() {
    check(2092)
}
#[test]
fn suite_2093() {
    check(2093)
}
#[test]
fn suite_2094() {
    check(2094)
}
#[test]
fn suite_2095() {
    check(2095)
}
#[test]
fn suite_2096() {
    check(2096)
}
#[test]
fn suite_2097() {
    check(2097)
}
#[test]
fn suite_2098() {
    check(2098)
}
#[test]
fn suite_2099() {
    check(2099)
}
#[test]
fn suite_2100() {
    check(2100)
}
#[test]
fn suite_2101() {
    check(2101)
}
#[test]
fn suite_2102() {
    check(2102)
}
#[test]
fn suite_2103() {
    check(2103)
}
#[test]
fn suite_2104() {
    check(2104)
}
#[test]
fn suite_2105() {
    check(2105)
}
#[test]
fn suite_2106() {
    check(2106)
}
#[test]
fn suite_2107() {
    check(2107)
}
#[test]
fn suite_2108() {
    check(2108)
}
#[test]
fn suite_2109() {
    check(2109)
}
#[test]
fn suite_2110() {
    check(2110)
}
#[test]
fn suite_2111() {
    check(2111)
}
#[test]
fn suite_2112() {
    check(2112)
}
#[test]
fn suite_2113() {
    check(2113)
}
#[test]
fn suite_2114() {
    check(2114)
}
#[test]
fn suite_2115() {
    check(2115)
}
#[test]
fn suite_2116() {
    check(2116)
}
#[test]
fn suite_2117() {
    check(2117)
}
#[test]
fn suite_2118() {
    check(2118)
}
#[test]
fn suite_2119() {
    check(2119)
}
#[test]
fn suite_2120() {
    check(2120)
}
#[test]
fn suite_2121() {
    check(2121)
}
#[test]
fn suite_2122() {
    check(2122)
}
#[test]
fn suite_2123() {
    check(2123)
}
#[test]
fn suite_2124() {
    check(2124)
}
#[test]
fn suite_2125() {
    check(2125)
}
#[test]
fn suite_2126() {
    check(2126)
}
#[test]
fn suite_2127() {
    check(2127)
}
#[test]
fn suite_2128() {
    check(2128)
}
#[test]
fn suite_2129() {
    check(2129)
}
#[test]
fn suite_2130() {
    check(2130)
}
#[test]
fn suite_2131() {
    check(2131)
}
#[test]
fn suite_2132() {
    check(2132)
}
#[test]
fn suite_2133() {
    check(2133)
}
#[test]
fn suite_2134() {
    check(2134)
}
#[test]
fn suite_2135() {
    check(2135)
}
#[test]
fn suite_2136() {
    check(2136)
}
#[test]
fn suite_2137() {
    check(2137)
}
#[test]
fn suite_2138() {
    check(2138)
}
#[test]
fn suite_2139() {
    check(2139)
}
#[test]
fn suite_2140() {
    check(2140)
}
#[test]
fn suite_2141() {
    check(2141)
}
#[test]
fn suite_2142() {
    check(2142)
}
#[test]
fn suite_2143() {
    check(2143)
}
#[test]
fn suite_2144() {
    check(2144)
}
#[test]
fn suite_2145() {
    check(2145)
}
#[test]
fn suite_2146() {
    check(2146)
}
#[test]
fn suite_2147() {
    check(2147)
}
#[test]
fn suite_2148() {
    check(2148)
}
#[test]
fn suite_2149() {
    check(2149)
}
#[test]
fn suite_2150() {
    check(2150)
}
#[test]
fn suite_2151() {
    check(2151)
}
#[test]
fn suite_2152() {
    check(2152)
}
#[test]
fn suite_2153() {
    check(2153)
}
#[test]
fn suite_2154() {
    check(2154)
}
#[test]
fn suite_2155() {
    check(2155)
}
#[test]
fn suite_2156() {
    check(2156)
}
#[test]
fn suite_2157() {
    check(2157)
}
#[test]
fn suite_2158() {
    check(2158)
}
#[test]
fn suite_2159() {
    check(2159)
}
#[test]
fn suite_2160() {
    check(2160)
}
#[test]
fn suite_2161() {
    check(2161)
}
#[test]
fn suite_2162() {
    check(2162)
}
#[test]
fn suite_2163() {
    check(2163)
}
#[test]
fn suite_2164() {
    check(2164)
}
#[test]
fn suite_2165() {
    check(2165)
}
#[test]
fn suite_2166() {
    check(2166)
}
#[test]
fn suite_2167() {
    check(2167)
}
#[test]
fn suite_2168() {
    check(2168)
}
#[test]
fn suite_2169() {
    check(2169)
}
#[test]
fn suite_2170() {
    check(2170)
}
#[test]
fn suite_2171() {
    check(2171)
}
#[test]
fn suite_2172() {
    check(2172)
}
#[test]
fn suite_2173() {
    check(2173)
}
#[test]
fn suite_2174() {
    check(2174)
}
#[test]
fn suite_2175() {
    check(2175)
}
#[test]
fn suite_2176() {
    check(2176)
}
#[test]
fn suite_2177() {
    check(2177)
}
#[test]
fn suite_2178() {
    check(2178)
}
#[test]
fn suite_2179() {
    check(2179)
}
#[test]
fn suite_2180() {
    check(2180)
}
#[test]
fn suite_2181() {
    check(2181)
}
#[test]
fn suite_2182() {
    check(2182)
}
#[test]
fn suite_2183() {
    check(2183)
}
#[test]
fn suite_2184() {
    check(2184)
}
#[test]
fn suite_2185() {
    check(2185)
}
#[test]
fn suite_2186() {
    check(2186)
}
#[test]
fn suite_2187() {
    check(2187)
}
#[test]
fn suite_2188() {
    check(2188)
}
#[test]
fn suite_2189() {
    check(2189)
}
#[test]
fn suite_2190() {
    check(2190)
}
#[test]
fn suite_2191() {
    check(2191)
}
#[test]
fn suite_2192() {
    check(2192)
}
#[test]
fn suite_2193() {
    check(2193)
}
#[test]
fn suite_2194() {
    check(2194)
}
#[test]
fn suite_2195() {
    check(2195)
}
#[test]
fn suite_2196() {
    check(2196)
}
#[test]
fn suite_2197() {
    check(2197)
}
#[test]
fn suite_2198() {
    check(2198)
}
#[test]
fn suite_2199() {
    check(2199)
}
#[test]
fn suite_2200() {
    check(2200)
}
#[test]
fn suite_2201() {
    check(2201)
}
#[test]
fn suite_2202() {
    check(2202)
}
#[test]
fn suite_2203() {
    check(2203)
}
#[test]
fn suite_2204() {
    check(2204)
}
#[test]
fn suite_2205() {
    check(2205)
}
#[test]
fn suite_2206() {
    check(2206)
}
#[test]
fn suite_2207() {
    check(2207)
}
#[test]
fn suite_2208() {
    check(2208)
}
#[test]
fn suite_2209() {
    check(2209)
}
#[test]
fn suite_2210() {
    check(2210)
}
#[test]
fn suite_2211() {
    check(2211)
}
#[test]
fn suite_2212() {
    check(2212)
}
#[test]
fn suite_2213() {
    check(2213)
}
#[test]
fn suite_2214() {
    check(2214)
}
#[test]
fn suite_2215() {
    check(2215)
}
#[test]
fn suite_2216() {
    check(2216)
}
#[test]
fn suite_2217() {
    check(2217)
}
#[test]
fn suite_2218() {
    check(2218)
}
#[test]
fn suite_2219() {
    check(2219)
}
#[test]
fn suite_2220() {
    check(2220)
}
#[test]
fn suite_2221() {
    check(2221)
}
#[test]
fn suite_2222() {
    check(2222)
}
#[test]
fn suite_2223() {
    check(2223)
}
#[test]
fn suite_2224() {
    check(2224)
}
#[test]
fn suite_2225() {
    check(2225)
}
#[test]
fn suite_2226() {
    check(2226)
}
#[test]
fn suite_2227() {
    check(2227)
}
#[test]
fn suite_2228() {
    check(2228)
}
#[test]
fn suite_2229() {
    check(2229)
}
#[test]
fn suite_2230() {
    check(2230)
}
#[test]
fn suite_2231() {
    check(2231)
}
#[test]
fn suite_2232() {
    check(2232)
}
#[test]
fn suite_2233() {
    check(2233)
}
#[test]
fn suite_2234() {
    check(2234)
}
#[test]
fn suite_2235() {
    check(2235)
}
#[test]
fn suite_2236() {
    check(2236)
}
#[test]
fn suite_2237() {
    check(2237)
}
#[test]
fn suite_2238() {
    check(2238)
}
#[test]
fn suite_2239() {
    check(2239)
}
#[test]
fn suite_2240() {
    check(2240)
}
#[test]
fn suite_2241() {
    check(2241)
}
#[test]
fn suite_2242() {
    check(2242)
}
#[test]
fn suite_2243() {
    check(2243)
}
#[test]
fn suite_2244() {
    check(2244)
}
#[test]
fn suite_2245() {
    check(2245)
}
#[test]
fn suite_2246() {
    check(2246)
}
#[test]
fn suite_2247() {
    check(2247)
}
#[test]
fn suite_2248() {
    check(2248)
}
#[test]
fn suite_2249() {
    check(2249)
}
#[test]
fn suite_2250() {
    check(2250)
}
#[test]
fn suite_2251() {
    check(2251)
}
#[test]
fn suite_2252() {
    check(2252)
}
#[test]
fn suite_2253() {
    check(2253)
}
#[test]
fn suite_2254() {
    check(2254)
}
#[test]
fn suite_2255() {
    check(2255)
}
#[test]
fn suite_2256() {
    check(2256)
}
#[test]
fn suite_2257() {
    check(2257)
}
#[test]
fn suite_2258() {
    check(2258)
}
#[test]
fn suite_2259() {
    check(2259)
}
#[test]
fn suite_2260() {
    check(2260)
}
#[test]
fn suite_2261() {
    check(2261)
}
#[test]
fn suite_2262() {
    check(2262)
}
#[test]
fn suite_2263() {
    check(2263)
}
#[test]
fn suite_2264() {
    check(2264)
}
#[test]
fn suite_2265() {
    check(2265)
}
#[test]
fn suite_2266() {
    check(2266)
}
#[test]
fn suite_2267() {
    check(2267)
}
#[test]
fn suite_2268() {
    check(2268)
}
#[test]
fn suite_2269() {
    check(2269)
}
#[test]
fn suite_2270() {
    check(2270)
}
#[test]
fn suite_2271() {
    check(2271)
}
#[test]
fn suite_2272() {
    check(2272)
}
#[test]
fn suite_2273() {
    check(2273)
}
#[test]
fn suite_2274() {
    check(2274)
}
#[test]
fn suite_2275() {
    check(2275)
}
#[test]
fn suite_2276() {
    check(2276)
}
#[test]
fn suite_2277() {
    check(2277)
}
#[test]
fn suite_2278() {
    check(2278)
}
#[test]
fn suite_2279() {
    check(2279)
}
#[test]
fn suite_2280() {
    check(2280)
}
#[test]
fn suite_2281() {
    check(2281)
}
#[test]
fn suite_2282() {
    check(2282)
}
#[test]
fn suite_2283() {
    check(2283)
}
#[test]
fn suite_2284() {
    check(2284)
}
#[test]
fn suite_2285() {
    check(2285)
}
#[test]
fn suite_2286() {
    check(2286)
}
#[test]
fn suite_2287() {
    check(2287)
}
#[test]
fn suite_2288() {
    check(2288)
}
#[test]
fn suite_2289() {
    check(2289)
}
#[test]
fn suite_2290() {
    check(2290)
}
#[test]
fn suite_2291() {
    check(2291)
}
#[test]
fn suite_2292() {
    check(2292)
}
#[test]
fn suite_2293() {
    check(2293)
}
#[test]
fn suite_2294() {
    check(2294)
}
#[test]
fn suite_2295() {
    check(2295)
}
#[test]
fn suite_2296() {
    check(2296)
}
#[test]
fn suite_2297() {
    check(2297)
}
#[test]
fn suite_2298() {
    check(2298)
}
#[test]
fn suite_2299() {
    check(2299)
}
#[test]
fn suite_2300() {
    check(2300)
}
#[test]
fn suite_2301() {
    check(2301)
}
#[test]
fn suite_2302() {
    check(2302)
}
#[test]
fn suite_2303() {
    check(2303)
}
#[test]
fn suite_2304() {
    check(2304)
}
#[test]
fn suite_2305() {
    check(2305)
}
#[test]
fn suite_2306() {
    check(2306)
}
#[test]
fn suite_2307() {
    check(2307)
}
#[test]
fn suite_2308() {
    check(2308)
}
#[test]
fn suite_2309() {
    check(2309)
}
#[test]
fn suite_2310() {
    check(2310)
}
#[test]
fn suite_2311() {
    check(2311)
}
#[test]
fn suite_2312() {
    check(2312)
}
#[test]
fn suite_2313() {
    check(2313)
}
#[test]
fn suite_2314() {
    check(2314)
}
#[test]
fn suite_2315() {
    check(2315)
}
#[test]
fn suite_2316() {
    check(2316)
}
#[test]
fn suite_2317() {
    check(2317)
}
#[test]
fn suite_2318() {
    check(2318)
}
#[test]
fn suite_2319() {
    check(2319)
}
#[test]
fn suite_2320() {
    check(2320)
}
#[test]
fn suite_2321() {
    check(2321)
}
#[test]
fn suite_2322() {
    check(2322)
}
#[test]
fn suite_2323() {
    check(2323)
}
#[test]
fn suite_2324() {
    check(2324)
}
#[test]
fn suite_2325() {
    check(2325)
}
#[test]
fn suite_2326() {
    check(2326)
}
#[test]
fn suite_2327() {
    check(2327)
}
#[test]
fn suite_2328() {
    check(2328)
}
#[test]
fn suite_2329() {
    check(2329)
}
#[test]
fn suite_2330() {
    check(2330)
}
#[test]
fn suite_2331() {
    check(2331)
}
#[test]
fn suite_2332() {
    check(2332)
}
#[test]
fn suite_2333() {
    check(2333)
}
#[test]
fn suite_2334() {
    check(2334)
}
#[test]
fn suite_2335() {
    check(2335)
}
#[test]
fn suite_2336() {
    check(2336)
}
#[test]
fn suite_2337() {
    check(2337)
}
#[test]
fn suite_2338() {
    check(2338)
}
#[test]
fn suite_2339() {
    check(2339)
}
#[test]
fn suite_2340() {
    check(2340)
}
#[test]
fn suite_2341() {
    check(2341)
}
#[test]
fn suite_2342() {
    check(2342)
}
#[test]
fn suite_2343() {
    check(2343)
}
#[test]
fn suite_2344() {
    check(2344)
}
#[test]
fn suite_2345() {
    check(2345)
}
#[test]
fn suite_2346() {
    check(2346)
}
#[test]
fn suite_2347() {
    check(2347)
}
#[test]
fn suite_2348() {
    check(2348)
}
#[test]
fn suite_2349() {
    check(2349)
}
#[test]
fn suite_2350() {
    check(2350)
}
#[test]
fn suite_2351() {
    check(2351)
}
#[test]
fn suite_2352() {
    check(2352)
}
#[test]
fn suite_2353() {
    check(2353)
}
#[test]
fn suite_2354() {
    check(2354)
}
#[test]
fn suite_2355() {
    check(2355)
}
#[test]
fn suite_2356() {
    check(2356)
}
#[test]
fn suite_2357() {
    check(2357)
}
#[test]
fn suite_2358() {
    check(2358)
}
#[test]
fn suite_2359() {
    check(2359)
}
#[test]
fn suite_2360() {
    check(2360)
}
#[test]
fn suite_2361() {
    check(2361)
}
#[test]
fn suite_2362() {
    check(2362)
}
#[test]
fn suite_2363() {
    check(2363)
}
#[test]
fn suite_2364() {
    check(2364)
}
#[test]
fn suite_2365() {
    check(2365)
}
#[test]
fn suite_2366() {
    check(2366)
}
#[test]
fn suite_2367() {
    check(2367)
}
#[test]
fn suite_2368() {
    check(2368)
}
#[test]
fn suite_2369() {
    check(2369)
}
#[test]
fn suite_2370() {
    check(2370)
}
#[test]
fn suite_2371() {
    check(2371)
}
#[test]
fn suite_2372() {
    check(2372)
}
#[test]
fn suite_2373() {
    check(2373)
}
#[test]
fn suite_2374() {
    check(2374)
}
#[test]
fn suite_2375() {
    check(2375)
}
#[test]
fn suite_2376() {
    check(2376)
}
#[test]
fn suite_2377() {
    check(2377)
}
#[test]
fn suite_2378() {
    check(2378)
}
#[test]
fn suite_2379() {
    check(2379)
}
#[test]
fn suite_2380() {
    check(2380)
}
#[test]
fn suite_2381() {
    check(2381)
}
#[test]
fn suite_2382() {
    check(2382)
}
#[test]
fn suite_2383() {
    check(2383)
}
#[test]
fn suite_2384() {
    check(2384)
}
#[test]
fn suite_2385() {
    check(2385)
}
#[test]
fn suite_2386() {
    check(2386)
}
#[test]
fn suite_2387() {
    check(2387)
}
#[test]
fn suite_2388() {
    check(2388)
}
#[test]
fn suite_2389() {
    check(2389)
}
#[test]
fn suite_2390() {
    check(2390)
}
#[test]
fn suite_2391() {
    check(2391)
}
#[test]
fn suite_2392() {
    check(2392)
}
#[test]
fn suite_2393() {
    check(2393)
}
#[test]
fn suite_2394() {
    check(2394)
}
#[test]
fn suite_2395() {
    check(2395)
}
#[test]
fn suite_2396() {
    check(2396)
}
#[test]
fn suite_2397() {
    check(2397)
}
#[test]
fn suite_2398() {
    check(2398)
}
#[test]
fn suite_2399() {
    check(2399)
}
#[test]
fn suite_2400() {
    check(2400)
}
#[test]
fn suite_2401() {
    check(2401)
}
#[test]
fn suite_2402() {
    check(2402)
}
#[test]
fn suite_2403() {
    check(2403)
}
#[test]
fn suite_2404() {
    check(2404)
}
#[test]
fn suite_2405() {
    check(2405)
}
#[test]
fn suite_2406() {
    check(2406)
}
#[test]
fn suite_2407() {
    check(2407)
}
#[test]
fn suite_2408() {
    check(2408)
}
#[test]
fn suite_2409() {
    check(2409)
}
#[test]
fn suite_2410() {
    check(2410)
}
#[test]
fn suite_2411() {
    check(2411)
}
#[test]
fn suite_2412() {
    check(2412)
}
#[test]
fn suite_2413() {
    check(2413)
}
#[test]
fn suite_2414() {
    check(2414)
}
#[test]
fn suite_2415() {
    check(2415)
}
#[test]
fn suite_2416() {
    check(2416)
}
#[test]
fn suite_2417() {
    check(2417)
}
#[test]
fn suite_2418() {
    check(2418)
}
#[test]
fn suite_2419() {
    check(2419)
}
#[test]
fn suite_2420() {
    check(2420)
}
#[test]
fn suite_2421() {
    check(2421)
}
#[test]
fn suite_2422() {
    check(2422)
}
#[test]
fn suite_2423() {
    check(2423)
}
#[test]
fn suite_2424() {
    check(2424)
}
#[test]
fn suite_2425() {
    check(2425)
}
#[test]
fn suite_2426() {
    check(2426)
}
#[test]
fn suite_2427() {
    check(2427)
}
#[test]
fn suite_2428() {
    check(2428)
}
#[test]
fn suite_2429() {
    check(2429)
}
#[test]
fn suite_2430() {
    check(2430)
}
#[test]
fn suite_2431() {
    check(2431)
}
#[test]
fn suite_2432() {
    check(2432)
}
#[test]
fn suite_2433() {
    check(2433)
}
#[test]
fn suite_2434() {
    check(2434)
}
#[test]
fn suite_2435() {
    check(2435)
}
#[test]
fn suite_2436() {
    check(2436)
}
#[test]
fn suite_2437() {
    check(2437)
}
#[test]
fn suite_2438() {
    check(2438)
}
#[test]
fn suite_2439() {
    check(2439)
}
#[test]
fn suite_2440() {
    check(2440)
}
#[test]
fn suite_2441() {
    check(2441)
}
#[test]
fn suite_2442() {
    check(2442)
}
#[test]
fn suite_2443() {
    check(2443)
}
#[test]
fn suite_2444() {
    check(2444)
}
#[test]
fn suite_2445() {
    check(2445)
}
#[test]
fn suite_2446() {
    check(2446)
}
#[test]
fn suite_2447() {
    check(2447)
}
#[test]
fn suite_2448() {
    check(2448)
}
#[test]
fn suite_2449() {
    check(2449)
}
#[test]
fn suite_2450() {
    check(2450)
}
#[test]
fn suite_2451() {
    check(2451)
}
#[test]
fn suite_2452() {
    check(2452)
}
#[test]
fn suite_2453() {
    check(2453)
}
#[test]
fn suite_2454() {
    check(2454)
}
#[test]
fn suite_2455() {
    check(2455)
}
#[test]
fn suite_2456() {
    check(2456)
}
#[test]
fn suite_2457() {
    check(2457)
}
#[test]
fn suite_2458() {
    check(2458)
}
#[test]
fn suite_2459() {
    check(2459)
}
#[test]
fn suite_2460() {
    check(2460)
}
#[test]
fn suite_2461() {
    check(2461)
}
#[test]
fn suite_2462() {
    check(2462)
}
#[test]
fn suite_2463() {
    check(2463)
}
#[test]
fn suite_2464() {
    check(2464)
}
#[test]
fn suite_2465() {
    check(2465)
}
#[test]
fn suite_2466() {
    check(2466)
}
#[test]
fn suite_2467() {
    check(2467)
}
#[test]
fn suite_2468() {
    check(2468)
}
#[test]
fn suite_2469() {
    check(2469)
}
#[test]
fn suite_2470() {
    check(2470)
}
#[test]
fn suite_2471() {
    check(2471)
}
#[test]
fn suite_2472() {
    check(2472)
}
#[test]
fn suite_2473() {
    check(2473)
}
#[test]
fn suite_2474() {
    check(2474)
}
#[test]
fn suite_2475() {
    check(2475)
}
#[test]
fn suite_2476() {
    check(2476)
}
#[test]
fn suite_2477() {
    check(2477)
}
#[test]
fn suite_2478() {
    check(2478)
}
#[test]
fn suite_2479() {
    check(2479)
}
#[test]
fn suite_2480() {
    check(2480)
}
#[test]
fn suite_2481() {
    check(2481)
}
#[test]
fn suite_2482() {
    check(2482)
}
#[test]
fn suite_2483() {
    check(2483)
}
#[test]
fn suite_2484() {
    check(2484)
}
#[test]
fn suite_2485() {
    check(2485)
}
#[test]
fn suite_2486() {
    check(2486)
}
#[test]
fn suite_2487() {
    check(2487)
}
#[test]
fn suite_2488() {
    check(2488)
}
#[test]
fn suite_2489() {
    check(2489)
}
#[test]
fn suite_2490() {
    check(2490)
}
#[test]
fn suite_2491() {
    check(2491)
}
#[test]
fn suite_2492() {
    check(2492)
}
#[test]
fn suite_2493() {
    check(2493)
}
#[test]
fn suite_2494() {
    check(2494)
}
#[test]
fn suite_2495() {
    check(2495)
}
#[test]
fn suite_2496() {
    check(2496)
}
#[test]
fn suite_2497() {
    check(2497)
}
#[test]
fn suite_2498() {
    check(2498)
}
#[test]
fn suite_2499() {
    check(2499)
}
#[test]
fn suite_2500() {
    check(2500)
}
#[test]
fn suite_2501() {
    check(2501)
}
#[test]
fn suite_2502() {
    check(2502)
}
#[test]
fn suite_2503() {
    check(2503)
}
#[test]
fn suite_2504() {
    check(2504)
}
#[test]
fn suite_2505() {
    check(2505)
}
#[test]
fn suite_2506() {
    check(2506)
}
#[test]
fn suite_2507() {
    check(2507)
}
#[test]
fn suite_2508() {
    check(2508)
}
#[test]
fn suite_2509() {
    check(2509)
}
#[test]
fn suite_2510() {
    check(2510)
}
#[test]
fn suite_2511() {
    check(2511)
}
#[test]
fn suite_2512() {
    check(2512)
}
#[test]
fn suite_2513() {
    check(2513)
}
#[test]
fn suite_2514() {
    check(2514)
}
#[test]
fn suite_2515() {
    check(2515)
}
#[test]
fn suite_2516() {
    check(2516)
}
#[test]
fn suite_2517() {
    check(2517)
}
#[test]
fn suite_2518() {
    check(2518)
}
#[test]
fn suite_2519() {
    check(2519)
}
#[test]
fn suite_2520() {
    check(2520)
}
#[test]
fn suite_2521() {
    check(2521)
}
#[test]
fn suite_2522() {
    check(2522)
}
#[test]
fn suite_2523() {
    check(2523)
}
#[test]
fn suite_2524() {
    check(2524)
}
#[test]
fn suite_2525() {
    check(2525)
}
#[test]
fn suite_2526() {
    check(2526)
}
#[test]
fn suite_2527() {
    check(2527)
}
#[test]
fn suite_2528() {
    check(2528)
}
#[test]
fn suite_2529() {
    check(2529)
}
#[test]
fn suite_2530() {
    check(2530)
}
#[test]
fn suite_2531() {
    check(2531)
}
#[test]
fn suite_2532() {
    check(2532)
}
#[test]
fn suite_2533() {
    check(2533)
}
#[test]
fn suite_2534() {
    check(2534)
}
#[test]
fn suite_2535() {
    check(2535)
}
#[test]
fn suite_2536() {
    check(2536)
}
#[test]
fn suite_2537() {
    check(2537)
}
#[test]
fn suite_2538() {
    check(2538)
}
#[test]
fn suite_2539() {
    check(2539)
}
#[test]
fn suite_2540() {
    check(2540)
}
#[test]
fn suite_2541() {
    check(2541)
}
#[test]
fn suite_2542() {
    check(2542)
}
#[test]
fn suite_2543() {
    check(2543)
}
#[test]
fn suite_2544() {
    check(2544)
}
#[test]
fn suite_2545() {
    check(2545)
}
#[test]
fn suite_2546() {
    check(2546)
}
#[test]
fn suite_2547() {
    check(2547)
}
#[test]
fn suite_2548() {
    check(2548)
}
#[test]
fn suite_2549() {
    check(2549)
}
#[test]
fn suite_2550() {
    check(2550)
}
#[test]
fn suite_2551() {
    check(2551)
}
#[test]
fn suite_2552() {
    check(2552)
}
#[test]
fn suite_2553() {
    check(2553)
}
#[test]
fn suite_2554() {
    check(2554)
}
#[test]
fn suite_2555() {
    check(2555)
}
#[test]
fn suite_2556() {
    check(2556)
}
#[test]
fn suite_2557() {
    check(2557)
}
#[test]
fn suite_2558() {
    check(2558)
}
#[test]
fn suite_2559() {
    check(2559)
}
#[test]
fn suite_2560() {
    check(2560)
}
#[test]
fn suite_2561() {
    check(2561)
}
#[test]
fn suite_2562() {
    check(2562)
}
#[test]
fn suite_2563() {
    check(2563)
}
#[test]
fn suite_2564() {
    check(2564)
}
#[test]
fn suite_2565() {
    check(2565)
}
#[test]
fn suite_2566() {
    check(2566)
}
#[test]
fn suite_2567() {
    check(2567)
}
#[test]
fn suite_2568() {
    check(2568)
}
#[test]
fn suite_2569() {
    check(2569)
}
#[test]
fn suite_2570() {
    check(2570)
}
#[test]
fn suite_2571() {
    check(2571)
}
#[test]
fn suite_2572() {
    check(2572)
}
#[test]
fn suite_2573() {
    check(2573)
}
#[test]
fn suite_2574() {
    check(2574)
}
#[test]
fn suite_2575() {
    check(2575)
}
#[test]
fn suite_2576() {
    check(2576)
}
#[test]
fn suite_2577() {
    check(2577)
}
#[test]
fn suite_2578() {
    check(2578)
}
#[test]
fn suite_2579() {
    check(2579)
}
#[test]
fn suite_2580() {
    check(2580)
}
#[test]
fn suite_2581() {
    check(2581)
}
#[test]
fn suite_2582() {
    check(2582)
}
#[test]
fn suite_2583() {
    check(2583)
}
#[test]
fn suite_2584() {
    check(2584)
}
#[test]
fn suite_2585() {
    check(2585)
}
#[test]
fn suite_2586() {
    check(2586)
}
#[test]
fn suite_2587() {
    check(2587)
}
#[test]
fn suite_2588() {
    check(2588)
}
#[test]
fn suite_2589() {
    check(2589)
}
#[test]
fn suite_2590() {
    check(2590)
}
#[test]
fn suite_2591() {
    check(2591)
}
#[test]
fn suite_2592() {
    check(2592)
}
#[test]
fn suite_2593() {
    check(2593)
}
#[test]
fn suite_2594() {
    check(2594)
}
#[test]
fn suite_2595() {
    check(2595)
}
#[test]
fn suite_2596() {
    check(2596)
}
#[test]
fn suite_2597() {
    check(2597)
}
#[test]
fn suite_2598() {
    check(2598)
}
#[test]
fn suite_2599() {
    check(2599)
}
#[test]
fn suite_2600() {
    check(2600)
}
#[test]
fn suite_2601() {
    check(2601)
}
#[test]
fn suite_2602() {
    check(2602)
}
#[test]
fn suite_2603() {
    check(2603)
}
#[test]
fn suite_2604() {
    check(2604)
}
#[test]
fn suite_2605() {
    check(2605)
}
#[test]
fn suite_2606() {
    check(2606)
}
#[test]
fn suite_2607() {
    check(2607)
}
#[test]
fn suite_2608() {
    check(2608)
}
#[test]
fn suite_2609() {
    check(2609)
}
#[test]
fn suite_2610() {
    check(2610)
}
#[test]
fn suite_2611() {
    check(2611)
}
#[test]
fn suite_2612() {
    check(2612)
}
#[test]
fn suite_2613() {
    check(2613)
}
#[test]
fn suite_2614() {
    check(2614)
}
#[test]
fn suite_2615() {
    check(2615)
}
#[test]
fn suite_2616() {
    check(2616)
}
#[test]
fn suite_2617() {
    check(2617)
}
#[test]
fn suite_2618() {
    check(2618)
}
#[test]
fn suite_2619() {
    check(2619)
}
#[test]
fn suite_2620() {
    check(2620)
}
#[test]
fn suite_2621() {
    check(2621)
}
#[test]
fn suite_2622() {
    check(2622)
}
#[test]
fn suite_2623() {
    check(2623)
}
#[test]
fn suite_2624() {
    check(2624)
}
#[test]
fn suite_2625() {
    check(2625)
}
#[test]
fn suite_2626() {
    check(2626)
}
#[test]
fn suite_2627() {
    check(2627)
}
#[test]
fn suite_2628() {
    check(2628)
}
#[test]
fn suite_2629() {
    check(2629)
}
#[test]
fn suite_2630() {
    check(2630)
}
#[test]
fn suite_2631() {
    check(2631)
}
#[test]
fn suite_2632() {
    check(2632)
}
#[test]
fn suite_2633() {
    check(2633)
}
#[test]
fn suite_2634() {
    check(2634)
}
#[test]
fn suite_2635() {
    check(2635)
}
#[test]
fn suite_2636() {
    check(2636)
}
#[test]
fn suite_2637() {
    check(2637)
}
#[test]
fn suite_2638() {
    check(2638)
}
#[test]
fn suite_2639() {
    check(2639)
}
#[test]
fn suite_2640() {
    check(2640)
}
#[test]
fn suite_2641() {
    check(2641)
}
#[test]
fn suite_2642() {
    check(2642)
}
#[test]
fn suite_2643() {
    check(2643)
}
#[test]
fn suite_2644() {
    check(2644)
}
#[test]
fn suite_2645() {
    check(2645)
}
#[test]
fn suite_2646() {
    check(2646)
}
#[test]
fn suite_2647() {
    check(2647)
}
#[test]
fn suite_2648() {
    check(2648)
}
#[test]
fn suite_2649() {
    check(2649)
}
#[test]
fn suite_2650() {
    check(2650)
}
#[test]
fn suite_2651() {
    check(2651)
}
#[test]
fn suite_2652() {
    check(2652)
}
#[test]
fn suite_2653() {
    check(2653)
}
#[test]
fn suite_2654() {
    check(2654)
}
#[test]
fn suite_2655() {
    check(2655)
}
#[test]
fn suite_2656() {
    check(2656)
}
#[test]
fn suite_2657() {
    check(2657)
}
#[test]
fn suite_2658() {
    check(2658)
}
#[test]
fn suite_2659() {
    check(2659)
}
#[test]
fn suite_2660() {
    check(2660)
}
#[test]
fn suite_2661() {
    check(2661)
}
#[test]
fn suite_2662() {
    check(2662)
}
#[test]
fn suite_2663() {
    check(2663)
}
#[test]
fn suite_2664() {
    check(2664)
}
#[test]
fn suite_2665() {
    check(2665)
}
#[test]
fn suite_2666() {
    check(2666)
}
#[test]
fn suite_2667() {
    check(2667)
}
#[test]
fn suite_2668() {
    check(2668)
}
#[test]
fn suite_2669() {
    check(2669)
}
#[test]
fn suite_2670() {
    check(2670)
}
#[test]
fn suite_2671() {
    check(2671)
}
#[test]
fn suite_2672() {
    check(2672)
}
#[test]
fn suite_2673() {
    check(2673)
}
#[test]
fn suite_2674() {
    check(2674)
}
#[test]
fn suite_2675() {
    check(2675)
}
#[test]
fn suite_2676() {
    check(2676)
}
#[test]
fn suite_2677() {
    check(2677)
}
#[test]
fn suite_2678() {
    check(2678)
}
#[test]
fn suite_2679() {
    check(2679)
}
#[test]
fn suite_2680() {
    check(2680)
}
#[test]
fn suite_2681() {
    check(2681)
}
#[test]
fn suite_2682() {
    check(2682)
}
#[test]
fn suite_2683() {
    check(2683)
}
#[test]
fn suite_2684() {
    check(2684)
}
#[test]
fn suite_2685() {
    check(2685)
}
#[test]
fn suite_2686() {
    check(2686)
}
#[test]
fn suite_2687() {
    check(2687)
}
#[test]
fn suite_2688() {
    check(2688)
}
#[test]
fn suite_2689() {
    check(2689)
}
#[test]
fn suite_2690() {
    check(2690)
}
#[test]
fn suite_2691() {
    check(2691)
}
#[test]
fn suite_2692() {
    check(2692)
}
#[test]
fn suite_2693() {
    check(2693)
}
#[test]
fn suite_2694() {
    check(2694)
}
#[test]
fn suite_2695() {
    check(2695)
}
#[test]
fn suite_2696() {
    check(2696)
}
#[test]
fn suite_2697() {
    check(2697)
}
#[test]
fn suite_2698() {
    check(2698)
}
#[test]
fn suite_2699() {
    check(2699)
}
#[test]
fn suite_2700() {
    check(2700)
}
#[test]
fn suite_2701() {
    check(2701)
}
#[test]
fn suite_2702() {
    check(2702)
}
#[test]
fn suite_2703() {
    check(2703)
}
#[test]
fn suite_2704() {
    check(2704)
}
#[test]
fn suite_2705() {
    check(2705)
}
#[test]
fn suite_2706() {
    check(2706)
}
#[test]
fn suite_2707() {
    check(2707)
}
#[test]
fn suite_2708() {
    check(2708)
}
#[test]
fn suite_2709() {
    check(2709)
}
#[test]
fn suite_2710() {
    check(2710)
}
#[test]
fn suite_2711() {
    check(2711)
}
#[test]
fn suite_2712() {
    check(2712)
}
#[test]
fn suite_2713() {
    check(2713)
}
#[test]
fn suite_2714() {
    check(2714)
}
#[test]
fn suite_2715() {
    check(2715)
}
#[test]
fn suite_2716() {
    check(2716)
}
#[test]
fn suite_2717() {
    check(2717)
}
#[test]
fn suite_2718() {
    check(2718)
}
#[test]
fn suite_2719() {
    check(2719)
}
#[test]
fn suite_2720() {
    check(2720)
}
#[test]
fn suite_2721() {
    check(2721)
}
#[test]
fn suite_2722() {
    check(2722)
}
#[test]
fn suite_2723() {
    check(2723)
}
#[test]
fn suite_2724() {
    check(2724)
}
#[test]
fn suite_2725() {
    check(2725)
}
#[test]
fn suite_2726() {
    check(2726)
}
#[test]
fn suite_2727() {
    check(2727)
}
#[test]
fn suite_2728() {
    check(2728)
}
#[test]
fn suite_2729() {
    check(2729)
}
#[test]
fn suite_2730() {
    check(2730)
}
#[test]
fn suite_2731() {
    check(2731)
}
#[test]
fn suite_2732() {
    check(2732)
}
#[test]
fn suite_2733() {
    check(2733)
}
#[test]
fn suite_2734() {
    check(2734)
}
#[test]
fn suite_2735() {
    check(2735)
}
#[test]
fn suite_2736() {
    check(2736)
}
#[test]
fn suite_2737() {
    check(2737)
}
#[test]
fn suite_2738() {
    check(2738)
}
#[test]
fn suite_2739() {
    check(2739)
}
#[test]
fn suite_2740() {
    check(2740)
}
#[test]
fn suite_2741() {
    check(2741)
}
#[test]
fn suite_2742() {
    check(2742)
}
#[test]
fn suite_2743() {
    check(2743)
}
#[test]
fn suite_2744() {
    check(2744)
}
#[test]
fn suite_2745() {
    check(2745)
}
#[test]
fn suite_2746() {
    check(2746)
}
#[test]
fn suite_2747() {
    check(2747)
}
#[test]
fn suite_2748() {
    check(2748)
}
#[test]
fn suite_2749() {
    check(2749)
}
#[test]
fn suite_2750() {
    check(2750)
}
#[test]
fn suite_2751() {
    check(2751)
}
#[test]
fn suite_2752() {
    check(2752)
}
#[test]
fn suite_2753() {
    check(2753)
}
#[test]
fn suite_2754() {
    check(2754)
}
#[test]
fn suite_2755() {
    check(2755)
}
#[test]
fn suite_2756() {
    check(2756)
}
#[test]
fn suite_2757() {
    check(2757)
}
#[test]
fn suite_2758() {
    check(2758)
}
#[test]
fn suite_2759() {
    check(2759)
}
#[test]
fn suite_2760() {
    check(2760)
}
#[test]
fn suite_2761() {
    check(2761)
}
#[test]
fn suite_2762() {
    check(2762)
}
#[test]
fn suite_2763() {
    check(2763)
}
#[test]
fn suite_2764() {
    check(2764)
}
#[test]
fn suite_2765() {
    check(2765)
}
#[test]
fn suite_2766() {
    check(2766)
}
#[test]
fn suite_2767() {
    check(2767)
}
#[test]
fn suite_2768() {
    check(2768)
}
#[test]
fn suite_2769() {
    check(2769)
}
#[test]
fn suite_2770() {
    check(2770)
}
#[test]
fn suite_2771() {
    check(2771)
}
#[test]
fn suite_2772() {
    check(2772)
}
#[test]
fn suite_2773() {
    check(2773)
}
#[test]
fn suite_2774() {
    check(2774)
}
#[test]
fn suite_2775() {
    check(2775)
}
#[test]
fn suite_2776() {
    check(2776)
}
#[test]
fn suite_2777() {
    check(2777)
}
#[test]
fn suite_2778() {
    check(2778)
}
#[test]
fn suite_2779() {
    check(2779)
}
#[test]
fn suite_2780() {
    check(2780)
}
#[test]
fn suite_2781() {
    check(2781)
}
#[test]
fn suite_2782() {
    check(2782)
}
#[test]
fn suite_2783() {
    check(2783)
}
#[test]
fn suite_2784() {
    check(2784)
}
#[test]
fn suite_2785() {
    check(2785)
}
#[test]
fn suite_2786() {
    check(2786)
}
#[test]
fn suite_2787() {
    check(2787)
}
#[test]
fn suite_2788() {
    check(2788)
}
#[test]
fn suite_2789() {
    check(2789)
}
#[test]
fn suite_2790() {
    check(2790)
}
#[test]
fn suite_2791() {
    check(2791)
}
#[test]
fn suite_2792() {
    check(2792)
}
#[test]
fn suite_2793() {
    check(2793)
}
#[test]
fn suite_2794() {
    check(2794)
}
#[test]
fn suite_2795() {
    check(2795)
}
#[test]
fn suite_2796() {
    check(2796)
}
#[test]
fn suite_2797() {
    check(2797)
}
#[test]
fn suite_2798() {
    check(2798)
}
#[test]
fn suite_2799() {
    check(2799)
}
#[test]
fn suite_2800() {
    check(2800)
}
#[test]
fn suite_2801() {
    check(2801)
}
#[test]
fn suite_2802() {
    check(2802)
}
#[test]
fn suite_2803() {
    check(2803)
}
#[test]
fn suite_2804() {
    check(2804)
}
#[test]
fn suite_2805() {
    check(2805)
}
#[test]
fn suite_2806() {
    check(2806)
}
#[test]
fn suite_2807() {
    check(2807)
}
#[test]
fn suite_2808() {
    check(2808)
}
#[test]
fn suite_2809() {
    check(2809)
}
#[test]
fn suite_2810() {
    check(2810)
}
#[test]
fn suite_2811() {
    check(2811)
}
#[test]
fn suite_2812() {
    check(2812)
}
#[test]
fn suite_2813() {
    check(2813)
}
#[test]
fn suite_2814() {
    check(2814)
}
#[test]
fn suite_2815() {
    check(2815)
}
#[test]
fn suite_2816() {
    check(2816)
}
#[test]
fn suite_2817() {
    check(2817)
}
#[test]
fn suite_2818() {
    check(2818)
}
#[test]
fn suite_2819() {
    check(2819)
}
#[test]
fn suite_2820() {
    check(2820)
}
#[test]
fn suite_2821() {
    check(2821)
}
#[test]
fn suite_2822() {
    check(2822)
}
#[test]
fn suite_2823() {
    check(2823)
}
#[test]
fn suite_2824() {
    check(2824)
}
#[test]
fn suite_2825() {
    check(2825)
}
#[test]
fn suite_2826() {
    check(2826)
}
#[test]
fn suite_2827() {
    check(2827)
}
#[test]
fn suite_2828() {
    check(2828)
}
#[test]
fn suite_2829() {
    check(2829)
}
#[test]
fn suite_2830() {
    check(2830)
}
#[test]
fn suite_2831() {
    check(2831)
}
#[test]
fn suite_2832() {
    check(2832)
}
#[test]
fn suite_2833() {
    check(2833)
}
#[test]
fn suite_2834() {
    check(2834)
}
#[test]
fn suite_2835() {
    check(2835)
}
#[test]
fn suite_2836() {
    check(2836)
}
#[test]
fn suite_2837() {
    check(2837)
}
#[test]
fn suite_2838() {
    check(2838)
}
#[test]
fn suite_2839() {
    check(2839)
}
#[test]
fn suite_2840() {
    check(2840)
}
#[test]
fn suite_2841() {
    check(2841)
}
#[test]
fn suite_2842() {
    check(2842)
}
#[test]
fn suite_2843() {
    check(2843)
}
#[test]
fn suite_2844() {
    check(2844)
}
#[test]
fn suite_2845() {
    check(2845)
}
#[test]
fn suite_2846() {
    check(2846)
}
#[test]
fn suite_2847() {
    check(2847)
}
#[test]
fn suite_2848() {
    check(2848)
}
#[test]
fn suite_2849() {
    check(2849)
}
#[test]
fn suite_2850() {
    check(2850)
}
#[test]
fn suite_2851() {
    check(2851)
}
#[test]
fn suite_2852() {
    check(2852)
}
#[test]
fn suite_2853() {
    check(2853)
}
#[test]
fn suite_2854() {
    check(2854)
}
#[test]
fn suite_2855() {
    check(2855)
}
#[test]
fn suite_2856() {
    check(2856)
}
#[test]
fn suite_2857() {
    check(2857)
}
#[test]
fn suite_2858() {
    check(2858)
}
#[test]
fn suite_2859() {
    check(2859)
}
#[test]
fn suite_2860() {
    check(2860)
}
#[test]
fn suite_2861() {
    check(2861)
}
#[test]
fn suite_2862() {
    check(2862)
}
#[test]
fn suite_2863() {
    check(2863)
}
#[test]
fn suite_2864() {
    check(2864)
}
#[test]
fn suite_2865() {
    check(2865)
}
#[test]
fn suite_2866() {
    check(2866)
}
#[test]
fn suite_2867() {
    check(2867)
}
#[test]
fn suite_2868() {
    check(2868)
}
#[test]
fn suite_2869() {
    check(2869)
}
#[test]
fn suite_2870() {
    check(2870)
}
#[test]
fn suite_2871() {
    check(2871)
}
#[test]
fn suite_2872() {
    check(2872)
}
#[test]
fn suite_2873() {
    check(2873)
}
#[test]
fn suite_2874() {
    check(2874)
}
#[test]
fn suite_2875() {
    check(2875)
}
#[test]
fn suite_2876() {
    check(2876)
}
#[test]
fn suite_2877() {
    check(2877)
}
#[test]
fn suite_2878() {
    check(2878)
}
#[test]
fn suite_2879() {
    check(2879)
}
#[test]
fn suite_2880() {
    check(2880)
}
#[test]
fn suite_2881() {
    check(2881)
}
#[test]
fn suite_2882() {
    check(2882)
}
#[test]
fn suite_2883() {
    check(2883)
}
#[test]
fn suite_2884() {
    check(2884)
}
#[test]
fn suite_2885() {
    check(2885)
}
#[test]
fn suite_2886() {
    check(2886)
}
#[test]
fn suite_2887() {
    check(2887)
}
#[test]
fn suite_2888() {
    check(2888)
}
#[test]
fn suite_2889() {
    check(2889)
}
#[test]
fn suite_2890() {
    check(2890)
}
#[test]
fn suite_2891() {
    check(2891)
}
#[test]
fn suite_2892() {
    check(2892)
}
#[test]
fn suite_2893() {
    check(2893)
}
#[test]
fn suite_2894() {
    check(2894)
}
#[test]
fn suite_2895() {
    check(2895)
}
#[test]
fn suite_2896() {
    check(2896)
}
#[test]
fn suite_2897() {
    check(2897)
}
#[test]
fn suite_2898() {
    check(2898)
}
#[test]
fn suite_2899() {
    check(2899)
}
#[test]
fn suite_2900() {
    check(2900)
}
#[test]
fn suite_2901() {
    check(2901)
}
#[test]
fn suite_2902() {
    check(2902)
}
#[test]
fn suite_2903() {
    check(2903)
}
#[test]
fn suite_2904() {
    check(2904)
}
#[test]
fn suite_2905() {
    check(2905)
}
#[test]
fn suite_2906() {
    check(2906)
}
#[test]
fn suite_2907() {
    check(2907)
}
#[test]
fn suite_2908() {
    check(2908)
}
#[test]
fn suite_2909() {
    check(2909)
}
#[test]
fn suite_2910() {
    check(2910)
}
#[test]
fn suite_2911() {
    check(2911)
}
#[test]
fn suite_2912() {
    check(2912)
}
#[test]
fn suite_2913() {
    check(2913)
}
#[test]
fn suite_2914() {
    check(2914)
}
#[test]
fn suite_2915() {
    check(2915)
}
#[test]
fn suite_2916() {
    check(2916)
}
#[test]
fn suite_2917() {
    check(2917)
}
#[test]
fn suite_2918() {
    check(2918)
}
#[test]
fn suite_2919() {
    check(2919)
}
#[test]
fn suite_2920() {
    check(2920)
}
#[test]
fn suite_2921() {
    check(2921)
}
#[test]
fn suite_2922() {
    check(2922)
}
#[test]
fn suite_2923() {
    check(2923)
}
#[test]
fn suite_2924() {
    check(2924)
}
#[test]
fn suite_2925() {
    check(2925)
}
#[test]
fn suite_2926() {
    check(2926)
}
#[test]
fn suite_2927() {
    check(2927)
}
#[test]
fn suite_2928() {
    check(2928)
}
#[test]
fn suite_2929() {
    check(2929)
}
#[test]
fn suite_2930() {
    check(2930)
}
#[test]
fn suite_2931() {
    check(2931)
}
#[test]
fn suite_2932() {
    check(2932)
}
#[test]
fn suite_2933() {
    check(2933)
}
#[test]
fn suite_2934() {
    check(2934)
}
#[test]
fn suite_2935() {
    check(2935)
}
#[test]
fn suite_2936() {
    check(2936)
}
#[test]
fn suite_2937() {
    check(2937)
}
#[test]
fn suite_2938() {
    check(2938)
}
#[test]
fn suite_2939() {
    check(2939)
}
#[test]
fn suite_2940() {
    check(2940)
}
#[test]
fn suite_2941() {
    check(2941)
}
#[test]
fn suite_2942() {
    check(2942)
}
#[test]
fn suite_2943() {
    check(2943)
}
#[test]
fn suite_2944() {
    check(2944)
}
#[test]
fn suite_2945() {
    check(2945)
}
#[test]
fn suite_2946() {
    check(2946)
}
#[test]
fn suite_2947() {
    check(2947)
}
#[test]
fn suite_2948() {
    check(2948)
}
#[test]
fn suite_2949() {
    check(2949)
}
#[test]
fn suite_2950() {
    check(2950)
}
#[test]
fn suite_2951() {
    check(2951)
}
#[test]
fn suite_2952() {
    check(2952)
}
#[test]
fn suite_2953() {
    check(2953)
}
#[test]
fn suite_2954() {
    check(2954)
}
#[test]
fn suite_2955() {
    check(2955)
}
#[test]
fn suite_2956() {
    check(2956)
}
#[test]
fn suite_2957() {
    check(2957)
}
#[test]
fn suite_2958() {
    check(2958)
}
#[test]
fn suite_2959() {
    check(2959)
}
#[test]
fn suite_2960() {
    check(2960)
}
#[test]
fn suite_2961() {
    check(2961)
}
#[test]
fn suite_2962() {
    check(2962)
}
#[test]
fn suite_2963() {
    check(2963)
}
#[test]
fn suite_2964() {
    check(2964)
}
#[test]
fn suite_2965() {
    check(2965)
}
#[test]
fn suite_2966() {
    check(2966)
}
#[test]
fn suite_2967() {
    check(2967)
}
#[test]
fn suite_2968() {
    check(2968)
}
#[test]
fn suite_2969() {
    check(2969)
}
#[test]
fn suite_2970() {
    check(2970)
}
#[test]
fn suite_2971() {
    check(2971)
}
#[test]
fn suite_2972() {
    check(2972)
}
#[test]
fn suite_2973() {
    check(2973)
}
#[test]
fn suite_2974() {
    check(2974)
}
#[test]
fn suite_2975() {
    check(2975)
}
#[test]
fn suite_2976() {
    check(2976)
}
#[test]
fn suite_2977() {
    check(2977)
}
#[test]
fn suite_2978() {
    check(2978)
}
#[test]
fn suite_2979() {
    check(2979)
}
#[test]
fn suite_2980() {
    check(2980)
}
#[test]
fn suite_2981() {
    check(2981)
}
#[test]
fn suite_2982() {
    check(2982)
}
#[test]
fn suite_2983() {
    check(2983)
}
#[test]
fn suite_2984() {
    check(2984)
}
#[test]
fn suite_2985() {
    check(2985)
}
#[test]
fn suite_2986() {
    check(2986)
}
#[test]
fn suite_2987() {
    check(2987)
}
#[test]
fn suite_2988() {
    check(2988)
}
#[test]
fn suite_2989() {
    check(2989)
}
#[test]
fn suite_2990() {
    check(2990)
}
#[test]
fn suite_2991() {
    check(2991)
}
#[test]
fn suite_2992() {
    check(2992)
}
#[test]
fn suite_2993() {
    check(2993)
}
#[test]
fn suite_2994() {
    check(2994)
}
#[test]
fn suite_2995() {
    check(2995)
}
#[test]
fn suite_2996() {
    check(2996)
}
#[test]
fn suite_2997() {
    check(2997)
}
#[test]
fn suite_2998() {
    check(2998)
}
#[test]
fn suite_2999() {
    check(2999)
}
#[test]
fn suite_3000() {
    check(3000)
}
#[test]
fn suite_3001() {
    check(3001)
}
#[test]
fn suite_3002() {
    check(3002)
}
#[test]
fn suite_3003() {
    check(3003)
}
#[test]
fn suite_3004() {
    check(3004)
}
#[test]
fn suite_3005() {
    check(3005)
}
#[test]
fn suite_3006() {
    check(3006)
}
#[test]
fn suite_3007() {
    check(3007)
}
#[test]
fn suite_3008() {
    check(3008)
}
#[test]
fn suite_3009() {
    check(3009)
}
#[test]
fn suite_3010() {
    check(3010)
}
#[test]
fn suite_3011() {
    check(3011)
}
#[test]
fn suite_3012() {
    check(3012)
}
#[test]
fn suite_3013() {
    check(3013)
}
#[test]
fn suite_3014() {
    check(3014)
}
#[test]
fn suite_3015() {
    check(3015)
}
#[test]
fn suite_3016() {
    check(3016)
}
#[test]
fn suite_3017() {
    check(3017)
}
#[test]
fn suite_3018() {
    check(3018)
}
#[test]
fn suite_3019() {
    check(3019)
}
#[test]
fn suite_3020() {
    check(3020)
}
#[test]
fn suite_3021() {
    check(3021)
}
#[test]
fn suite_3022() {
    check(3022)
}
#[test]
fn suite_3023() {
    check(3023)
}
#[test]
fn suite_3024() {
    check(3024)
}
#[test]
fn suite_3025() {
    check(3025)
}
#[test]
fn suite_3026() {
    check(3026)
}
#[test]
fn suite_3027() {
    check(3027)
}
#[test]
fn suite_3028() {
    check(3028)
}
#[test]
fn suite_3029() {
    check(3029)
}
#[test]
fn suite_3030() {
    check(3030)
}
#[test]
fn suite_3031() {
    check(3031)
}
#[test]
fn suite_3032() {
    check(3032)
}
#[test]
fn suite_3033() {
    check(3033)
}
#[test]
fn suite_3034() {
    check(3034)
}
#[test]
fn suite_3035() {
    check(3035)
}
#[test]
fn suite_3036() {
    check(3036)
}
#[test]
fn suite_3037() {
    check(3037)
}
#[test]
fn suite_3038() {
    check(3038)
}
#[test]
fn suite_3039() {
    check(3039)
}
#[test]
fn suite_3040() {
    check(3040)
}
#[test]
fn suite_3041() {
    check(3041)
}
#[test]
fn suite_3042() {
    check(3042)
}
#[test]
fn suite_3043() {
    check(3043)
}
#[test]
fn suite_3044() {
    check(3044)
}
#[test]
fn suite_3045() {
    check(3045)
}
#[test]
fn suite_3046() {
    check(3046)
}
#[test]
fn suite_3047() {
    check(3047)
}
#[test]
fn suite_3048() {
    check(3048)
}
#[test]
fn suite_3049() {
    check(3049)
}
#[test]
fn suite_3050() {
    check(3050)
}
#[test]
fn suite_3051() {
    check(3051)
}
#[test]
fn suite_3052() {
    check(3052)
}
#[test]
fn suite_3053() {
    check(3053)
}
#[test]
fn suite_3054() {
    check(3054)
}
#[test]
fn suite_3055() {
    check(3055)
}
#[test]
fn suite_3056() {
    check(3056)
}
#[test]
fn suite_3057() {
    check(3057)
}
#[test]
fn suite_3058() {
    check(3058)
}
#[test]
fn suite_3059() {
    check(3059)
}
#[test]
fn suite_3060() {
    check(3060)
}
#[test]
fn suite_3061() {
    check(3061)
}
#[test]
fn suite_3062() {
    check(3062)
}
#[test]
fn suite_3063() {
    check(3063)
}
#[test]
fn suite_3064() {
    check(3064)
}
#[test]
fn suite_3065() {
    check(3065)
}
#[test]
fn suite_3066() {
    check(3066)
}
#[test]
fn suite_3067() {
    check(3067)
}
#[test]
fn suite_3068() {
    check(3068)
}
#[test]
fn suite_3069() {
    check(3069)
}
#[test]
fn suite_3070() {
    check(3070)
}
#[test]
fn suite_3071() {
    check(3071)
}
#[test]
fn suite_3072() {
    check(3072)
}
#[test]
fn suite_3073() {
    check(3073)
}
#[test]
fn suite_3074() {
    check(3074)
}
#[test]
fn suite_3075() {
    check(3075)
}
#[test]
fn suite_3076() {
    check(3076)
}
#[test]
fn suite_3077() {
    check(3077)
}
#[test]
fn suite_3078() {
    check(3078)
}
#[test]
fn suite_3079() {
    check(3079)
}
#[test]
fn suite_3080() {
    check(3080)
}
#[test]
fn suite_3081() {
    check(3081)
}
#[test]
fn suite_3082() {
    check(3082)
}
#[test]
fn suite_3083() {
    check(3083)
}
#[test]
fn suite_3084() {
    check(3084)
}
#[test]
fn suite_3085() {
    check(3085)
}
#[test]
fn suite_3086() {
    check(3086)
}
#[test]
fn suite_3087() {
    check(3087)
}
#[test]
fn suite_3088() {
    check(3088)
}
#[test]
fn suite_3089() {
    check(3089)
}
#[test]
fn suite_3090() {
    check(3090)
}
#[test]
fn suite_3091() {
    check(3091)
}
#[test]
fn suite_3092() {
    check(3092)
}
#[test]
fn suite_3093() {
    check(3093)
}
#[test]
fn suite_3094() {
    check(3094)
}
#[test]
fn suite_3095() {
    check(3095)
}
#[test]
fn suite_3096() {
    check(3096)
}
#[test]
fn suite_3097() {
    check(3097)
}
#[test]
fn suite_3098() {
    check(3098)
}
#[test]
fn suite_3099() {
    check(3099)
}
#[test]
fn suite_3100() {
    check(3100)
}
#[test]
fn suite_3101() {
    check(3101)
}
#[test]
fn suite_3102() {
    check(3102)
}
#[test]
fn suite_3103() {
    check(3103)
}
#[test]
fn suite_3104() {
    check(3104)
}
#[test]
fn suite_3105() {
    check(3105)
}
#[test]
fn suite_3106() {
    check(3106)
}
#[test]
fn suite_3107() {
    check(3107)
}
#[test]
fn suite_3108() {
    check(3108)
}
#[test]
fn suite_3109() {
    check(3109)
}
#[test]
fn suite_3110() {
    check(3110)
}
#[test]
fn suite_3111() {
    check(3111)
}
#[test]
fn suite_3112() {
    check(3112)
}
#[test]
fn suite_3113() {
    check(3113)
}
#[test]
fn suite_3114() {
    check(3114)
}
#[test]
fn suite_3115() {
    check(3115)
}
#[test]
fn suite_3116() {
    check(3116)
}
#[test]
fn suite_3117() {
    check(3117)
}
#[test]
fn suite_3118() {
    check(3118)
}
#[test]
fn suite_3119() {
    check(3119)
}
#[test]
fn suite_3120() {
    check(3120)
}
#[test]
fn suite_3121() {
    check(3121)
}
#[test]
fn suite_3122() {
    check(3122)
}
#[test]
fn suite_3123() {
    check(3123)
}
#[test]
fn suite_3124() {
    check(3124)
}
#[test]
fn suite_3125() {
    check(3125)
}
#[test]
fn suite_3126() {
    check(3126)
}
#[test]
fn suite_3127() {
    check(3127)
}
#[test]
fn suite_3128() {
    check(3128)
}
#[test]
fn suite_3129() {
    check(3129)
}
#[test]
fn suite_3130() {
    check(3130)
}
#[test]
fn suite_3131() {
    check(3131)
}
#[test]
fn suite_3132() {
    check(3132)
}
#[test]
fn suite_3133() {
    check(3133)
}
#[test]
fn suite_3134() {
    check(3134)
}
#[test]
fn suite_3135() {
    check(3135)
}
#[test]
fn suite_3136() {
    check(3136)
}
#[test]
fn suite_3137() {
    check(3137)
}
#[test]
fn suite_3138() {
    check(3138)
}
#[test]
fn suite_3139() {
    check(3139)
}
#[test]
fn suite_3140() {
    check(3140)
}
#[test]
fn suite_3141() {
    check(3141)
}
#[test]
fn suite_3142() {
    check(3142)
}
#[test]
fn suite_3143() {
    check(3143)
}
#[test]
fn suite_3144() {
    check(3144)
}
#[test]
fn suite_3145() {
    check(3145)
}
#[test]
fn suite_3146() {
    check(3146)
}
#[test]
fn suite_3147() {
    check(3147)
}
#[test]
fn suite_3148() {
    check(3148)
}
#[test]
fn suite_3149() {
    check(3149)
}
#[test]
fn suite_3150() {
    check(3150)
}
#[test]
fn suite_3151() {
    check(3151)
}
#[test]
fn suite_3152() {
    check(3152)
}
#[test]
fn suite_3153() {
    check(3153)
}
#[test]
fn suite_3154() {
    check(3154)
}
#[test]
fn suite_3155() {
    check(3155)
}
#[test]
fn suite_3156() {
    check(3156)
}
#[test]
fn suite_3157() {
    check(3157)
}
#[test]
fn suite_3158() {
    check(3158)
}
#[test]
fn suite_3159() {
    check(3159)
}
#[test]
fn suite_3160() {
    check(3160)
}
#[test]
fn suite_3161() {
    check(3161)
}
#[test]
fn suite_3162() {
    check(3162)
}
#[test]
fn suite_3163() {
    check(3163)
}
#[test]
fn suite_3164() {
    check(3164)
}
#[test]
fn suite_3165() {
    check(3165)
}
#[test]
fn suite_3166() {
    check(3166)
}
#[test]
fn suite_3167() {
    check(3167)
}
#[test]
fn suite_3168() {
    check(3168)
}
#[test]
fn suite_3169() {
    check(3169)
}
#[test]
fn suite_3170() {
    check(3170)
}
#[test]
fn suite_3171() {
    check(3171)
}
#[test]
fn suite_3172() {
    check(3172)
}
#[test]
fn suite_3173() {
    check(3173)
}
#[test]
fn suite_3174() {
    check(3174)
}
#[test]
fn suite_3175() {
    check(3175)
}
#[test]
fn suite_3176() {
    check(3176)
}
#[test]
fn suite_3177() {
    check(3177)
}
#[test]
fn suite_3178() {
    check(3178)
}
#[test]
fn suite_3179() {
    check(3179)
}
#[test]
fn suite_3180() {
    check(3180)
}
#[test]
fn suite_3181() {
    check(3181)
}
#[test]
fn suite_3182() {
    check(3182)
}
#[test]
fn suite_3183() {
    check(3183)
}
#[test]
fn suite_3184() {
    check(3184)
}
#[test]
fn suite_3185() {
    check(3185)
}
#[test]
fn suite_3186() {
    check(3186)
}
#[test]
fn suite_3187() {
    check(3187)
}
#[test]
fn suite_3188() {
    check(3188)
}
#[test]
fn suite_3189() {
    check(3189)
}
#[test]
fn suite_3190() {
    check(3190)
}
#[test]
fn suite_3191() {
    check(3191)
}
#[test]
fn suite_3192() {
    check(3192)
}
#[test]
fn suite_3193() {
    check(3193)
}
#[test]
fn suite_3194() {
    check(3194)
}
#[test]
fn suite_3195() {
    check(3195)
}
#[test]
fn suite_3196() {
    check(3196)
}
#[test]
fn suite_3197() {
    check(3197)
}
#[test]
fn suite_3198() {
    check(3198)
}
#[test]
fn suite_3199() {
    check(3199)
}
#[test]
fn suite_3200() {
    check(3200)
}
#[test]
fn suite_3201() {
    check(3201)
}
#[test]
fn suite_3202() {
    check(3202)
}
#[test]
fn suite_3203() {
    check(3203)
}
#[test]
fn suite_3204() {
    check(3204)
}
#[test]
fn suite_3205() {
    check(3205)
}
#[test]
fn suite_3206() {
    check(3206)
}
#[test]
fn suite_3207() {
    check(3207)
}
#[test]
fn suite_3208() {
    check(3208)
}
#[test]
fn suite_3209() {
    check(3209)
}
#[test]
fn suite_3210() {
    check(3210)
}
#[test]
fn suite_3211() {
    check(3211)
}
#[test]
fn suite_3212() {
    check(3212)
}
#[test]
fn suite_3213() {
    check(3213)
}
#[test]
fn suite_3214() {
    check(3214)
}
#[test]
fn suite_3215() {
    check(3215)
}
#[test]
fn suite_3216() {
    check(3216)
}
#[test]
fn suite_3217() {
    check(3217)
}
#[test]
fn suite_3218() {
    check(3218)
}
#[test]
fn suite_3219() {
    check(3219)
}
#[test]
fn suite_3220() {
    check(3220)
}
#[test]
fn suite_3221() {
    check(3221)
}
#[test]
fn suite_3222() {
    check(3222)
}
#[test]
fn suite_3223() {
    check(3223)
}
#[test]
fn suite_3224() {
    check(3224)
}
#[test]
fn suite_3225() {
    check(3225)
}
#[test]
fn suite_3226() {
    check(3226)
}
#[test]
fn suite_3227() {
    check(3227)
}
#[test]
fn suite_3228() {
    check(3228)
}
#[test]
fn suite_3229() {
    check(3229)
}
#[test]
fn suite_3230() {
    check(3230)
}
#[test]
fn suite_3231() {
    check(3231)
}
#[test]
fn suite_3232() {
    check(3232)
}
#[test]
fn suite_3233() {
    check(3233)
}
#[test]
fn suite_3234() {
    check(3234)
}
#[test]
fn suite_3235() {
    check(3235)
}
#[test]
fn suite_3236() {
    check(3236)
}
#[test]
fn suite_3237() {
    check(3237)
}
#[test]
fn suite_3238() {
    check(3238)
}
#[test]
fn suite_3239() {
    check(3239)
}
#[test]
fn suite_3240() {
    check(3240)
}
#[test]
fn suite_3241() {
    check(3241)
}
#[test]
fn suite_3242() {
    check(3242)
}
#[test]
fn suite_3243() {
    check(3243)
}
#[test]
fn suite_3244() {
    check(3244)
}
#[test]
fn suite_3245() {
    check(3245)
}
#[test]
fn suite_3246() {
    check(3246)
}
#[test]
fn suite_3247() {
    check(3247)
}
#[test]
fn suite_3248() {
    check(3248)
}
#[test]
fn suite_3249() {
    check(3249)
}
#[test]
fn suite_3250() {
    check(3250)
}
#[test]
fn suite_3251() {
    check(3251)
}
#[test]
fn suite_3252() {
    check(3252)
}
#[test]
fn suite_3253() {
    check(3253)
}
#[test]
fn suite_3254() {
    check(3254)
}
#[test]
fn suite_3255() {
    check(3255)
}
#[test]
fn suite_3256() {
    check(3256)
}
#[test]
fn suite_3257() {
    check(3257)
}
#[test]
fn suite_3258() {
    check(3258)
}
#[test]
fn suite_3259() {
    check(3259)
}
#[test]
fn suite_3260() {
    check(3260)
}
#[test]
fn suite_3261() {
    check(3261)
}
#[test]
fn suite_3262() {
    check(3262)
}
#[test]
fn suite_3263() {
    check(3263)
}
#[test]
fn suite_3264() {
    check(3264)
}
#[test]
fn suite_3265() {
    check(3265)
}
#[test]
fn suite_3266() {
    check(3266)
}
#[test]
fn suite_3267() {
    check(3267)
}
#[test]
fn suite_3268() {
    check(3268)
}
#[test]
fn suite_3269() {
    check(3269)
}
#[test]
fn suite_3270() {
    check(3270)
}
#[test]
fn suite_3271() {
    check(3271)
}
#[test]
fn suite_3272() {
    check(3272)
}
#[test]
fn suite_3273() {
    check(3273)
}
#[test]
fn suite_3274() {
    check(3274)
}
#[test]
fn suite_3275() {
    check(3275)
}
#[test]
fn suite_3276() {
    check(3276)
}
#[test]
fn suite_3277() {
    check(3277)
}
#[test]
fn suite_3278() {
    check(3278)
}
#[test]
fn suite_3279() {
    check(3279)
}
#[test]
fn suite_3280() {
    check(3280)
}
#[test]
fn suite_3281() {
    check(3281)
}
#[test]
fn suite_3282() {
    check(3282)
}
#[test]
fn suite_3283() {
    check(3283)
}
#[test]
fn suite_3284() {
    check(3284)
}
#[test]
fn suite_3285() {
    check(3285)
}
#[test]
fn suite_3286() {
    check(3286)
}
#[test]
fn suite_3287() {
    check(3287)
}
#[test]
fn suite_3288() {
    check(3288)
}
#[test]
fn suite_3289() {
    check(3289)
}
#[test]
fn suite_3290() {
    check(3290)
}
#[test]
fn suite_3291() {
    check(3291)
}
#[test]
fn suite_3292() {
    check(3292)
}
#[test]
fn suite_3293() {
    check(3293)
}
#[test]
fn suite_3294() {
    check(3294)
}
#[test]
fn suite_3295() {
    check(3295)
}
#[test]
fn suite_3296() {
    check(3296)
}
#[test]
fn suite_3297() {
    check(3297)
}
#[test]
fn suite_3298() {
    check(3298)
}
#[test]
fn suite_3299() {
    check(3299)
}
#[test]
fn suite_3300() {
    check(3300)
}
#[test]
fn suite_3301() {
    check(3301)
}
#[test]
fn suite_3302() {
    check(3302)
}
#[test]
fn suite_3303() {
    check(3303)
}
#[test]
fn suite_3304() {
    check(3304)
}
#[test]
fn suite_3305() {
    check(3305)
}
#[test]
fn suite_3306() {
    check(3306)
}
#[test]
fn suite_3307() {
    check(3307)
}
#[test]
fn suite_3308() {
    check(3308)
}
#[test]
fn suite_3309() {
    check(3309)
}
#[test]
fn suite_3310() {
    check(3310)
}
#[test]
fn suite_3311() {
    check(3311)
}
#[test]
fn suite_3312() {
    check(3312)
}
#[test]
fn suite_3313() {
    check(3313)
}
#[test]
fn suite_3314() {
    check(3314)
}
#[test]
fn suite_3315() {
    check(3315)
}
#[test]
fn suite_3316() {
    check(3316)
}
#[test]
fn suite_3317() {
    check(3317)
}
#[test]
fn suite_3318() {
    check(3318)
}
#[test]
fn suite_3319() {
    check(3319)
}
#[test]
fn suite_3320() {
    check(3320)
}
#[test]
fn suite_3321() {
    check(3321)
}
#[test]
fn suite_3322() {
    check(3322)
}
#[test]
fn suite_3323() {
    check(3323)
}
#[test]
fn suite_3324() {
    check(3324)
}
#[test]
fn suite_3325() {
    check(3325)
}
#[test]
fn suite_3326() {
    check(3326)
}
#[test]
fn suite_3327() {
    check(3327)
}
#[test]
fn suite_3328() {
    check(3328)
}
#[test]
fn suite_3329() {
    check(3329)
}
#[test]
fn suite_3330() {
    check(3330)
}
#[test]
fn suite_3331() {
    check(3331)
}
#[test]
fn suite_3332() {
    check(3332)
}
#[test]
fn suite_3333() {
    check(3333)
}
#[test]
fn suite_3334() {
    check(3334)
}
#[test]
fn suite_3335() {
    check(3335)
}
#[test]
fn suite_3336() {
    check(3336)
}
#[test]
fn suite_3337() {
    check(3337)
}
#[test]
fn suite_3338() {
    check(3338)
}
#[test]
fn suite_3339() {
    check(3339)
}
#[test]
fn suite_3340() {
    check(3340)
}
#[test]
fn suite_3341() {
    check(3341)
}
#[test]
fn suite_3342() {
    check(3342)
}
#[test]
fn suite_3343() {
    check(3343)
}
#[test]
fn suite_3344() {
    check(3344)
}
#[test]
fn suite_3345() {
    check(3345)
}
#[test]
fn suite_3346() {
    check(3346)
}
#[test]
fn suite_3347() {
    check(3347)
}
#[test]
fn suite_3348() {
    check(3348)
}
#[test]
fn suite_3349() {
    check(3349)
}
#[test]
fn suite_3350() {
    check(3350)
}
#[test]
fn suite_3351() {
    check(3351)
}
#[test]
fn suite_3352() {
    check(3352)
}
#[test]
fn suite_3353() {
    check(3353)
}
#[test]
fn suite_3354() {
    check(3354)
}
#[test]
fn suite_3355() {
    check(3355)
}
#[test]
fn suite_3356() {
    check(3356)
}
#[test]
fn suite_3357() {
    check(3357)
}
#[test]
fn suite_3358() {
    check(3358)
}
#[test]
fn suite_3359() {
    check(3359)
}
#[test]
fn suite_3360() {
    check(3360)
}
#[test]
fn suite_3361() {
    check(3361)
}
#[test]
fn suite_3362() {
    check(3362)
}
#[test]
fn suite_3363() {
    check(3363)
}
#[test]
fn suite_3364() {
    check(3364)
}
#[test]
fn suite_3365() {
    check(3365)
}
#[test]
fn suite_3366() {
    check(3366)
}
#[test]
fn suite_3367() {
    check(3367)
}
#[test]
fn suite_3368() {
    check(3368)
}
#[test]
fn suite_3369() {
    check(3369)
}
#[test]
fn suite_3370() {
    check(3370)
}
#[test]
fn suite_3371() {
    check(3371)
}
#[test]
fn suite_3372() {
    check(3372)
}
#[test]
fn suite_3373() {
    check(3373)
}
#[test]
fn suite_3374() {
    check(3374)
}
#[test]
fn suite_3375() {
    check(3375)
}
#[test]
fn suite_3376() {
    check(3376)
}
#[test]
fn suite_3377() {
    check(3377)
}
#[test]
fn suite_3378() {
    check(3378)
}
#[test]
fn suite_3379() {
    check(3379)
}
#[test]
fn suite_3380() {
    check(3380)
}
#[test]
fn suite_3381() {
    check(3381)
}
#[test]
fn suite_3382() {
    check(3382)
}
#[test]
fn suite_3383() {
    check(3383)
}
#[test]
fn suite_3384() {
    check(3384)
}
#[test]
fn suite_3385() {
    check(3385)
}
#[test]
fn suite_3386() {
    check(3386)
}
#[test]
fn suite_3387() {
    check(3387)
}
#[test]
fn suite_3388() {
    check(3388)
}
#[test]
fn suite_3389() {
    check(3389)
}
#[test]
fn suite_3390() {
    check(3390)
}
#[test]
fn suite_3391() {
    check(3391)
}
#[test]
fn suite_3392() {
    check(3392)
}
#[test]
fn suite_3393() {
    check(3393)
}
#[test]
fn suite_3394() {
    check(3394)
}
#[test]
fn suite_3395() {
    check(3395)
}
#[test]
fn suite_3396() {
    check(3396)
}
#[test]
fn suite_3397() {
    check(3397)
}
#[test]
fn suite_3398() {
    check(3398)
}
#[test]
fn suite_3399() {
    check(3399)
}
#[test]
fn suite_3400() {
    check(3400)
}
#[test]
fn suite_3401() {
    check(3401)
}
#[test]
fn suite_3402() {
    check(3402)
}
#[test]
fn suite_3403() {
    check(3403)
}
#[test]
fn suite_3404() {
    check(3404)
}
#[test]
fn suite_3405() {
    check(3405)
}
#[test]
fn suite_3406() {
    check(3406)
}
#[test]
fn suite_3407() {
    check(3407)
}
#[test]
fn suite_3408() {
    check(3408)
}
#[test]
fn suite_3409() {
    check(3409)
}
#[test]
fn suite_3410() {
    check(3410)
}
#[test]
fn suite_3411() {
    check(3411)
}
#[test]
fn suite_3412() {
    check(3412)
}
#[test]
fn suite_3413() {
    check(3413)
}
#[test]
fn suite_3414() {
    check(3414)
}
#[test]
fn suite_3415() {
    check(3415)
}
#[test]
fn suite_3416() {
    check(3416)
}
#[test]
fn suite_3417() {
    check(3417)
}
#[test]
fn suite_3418() {
    check(3418)
}
#[test]
fn suite_3419() {
    check(3419)
}
#[test]
fn suite_3420() {
    check(3420)
}
#[test]
fn suite_3421() {
    check(3421)
}
#[test]
fn suite_3422() {
    check(3422)
}
#[test]
fn suite_3423() {
    check(3423)
}
#[test]
fn suite_3424() {
    check(3424)
}
#[test]
fn suite_3425() {
    check(3425)
}
#[test]
fn suite_3426() {
    check(3426)
}
#[test]
fn suite_3427() {
    check(3427)
}
#[test]
fn suite_3428() {
    check(3428)
}
#[test]
fn suite_3429() {
    check(3429)
}
#[test]
fn suite_3430() {
    check(3430)
}
#[test]
fn suite_3431() {
    check(3431)
}
#[test]
fn suite_3432() {
    check(3432)
}
#[test]
fn suite_3433() {
    check(3433)
}
#[test]
fn suite_3434() {
    check(3434)
}
#[test]
fn suite_3435() {
    check(3435)
}
#[test]
fn suite_3436() {
    check(3436)
}
#[test]
fn suite_3437() {
    check(3437)
}
#[test]
fn suite_3438() {
    check(3438)
}
#[test]
fn suite_3439() {
    check(3439)
}
#[test]
fn suite_3440() {
    check(3440)
}
#[test]
fn suite_3441() {
    check(3441)
}
#[test]
fn suite_3442() {
    check(3442)
}
#[test]
fn suite_3443() {
    check(3443)
}
#[test]
fn suite_3444() {
    check(3444)
}
#[test]
fn suite_3445() {
    check(3445)
}
#[test]
fn suite_3446() {
    check(3446)
}
#[test]
fn suite_3447() {
    check(3447)
}
#[test]
fn suite_3448() {
    check(3448)
}
#[test]
fn suite_3449() {
    check(3449)
}
#[test]
fn suite_3450() {
    check(3450)
}
#[test]
fn suite_3451() {
    check(3451)
}
#[test]
fn suite_3452() {
    check(3452)
}
#[test]
fn suite_3453() {
    check(3453)
}
#[test]
fn suite_3454() {
    check(3454)
}
#[test]
fn suite_3455() {
    check(3455)
}
#[test]
fn suite_3456() {
    check(3456)
}
#[test]
fn suite_3457() {
    check(3457)
}
#[test]
fn suite_3458() {
    check(3458)
}
#[test]
fn suite_3459() {
    check(3459)
}
#[test]
fn suite_3460() {
    check(3460)
}
#[test]
fn suite_3461() {
    check(3461)
}
#[test]
fn suite_3462() {
    check(3462)
}
#[test]
fn suite_3463() {
    check(3463)
}
#[test]
fn suite_3464() {
    check(3464)
}
#[test]
fn suite_3465() {
    check(3465)
}
#[test]
fn suite_3466() {
    check(3466)
}
#[test]
fn suite_3467() {
    check(3467)
}
#[test]
fn suite_3468() {
    check(3468)
}
#[test]
fn suite_3469() {
    check(3469)
}
#[test]
fn suite_3470() {
    check(3470)
}
#[test]
fn suite_3471() {
    check(3471)
}
#[test]
fn suite_3472() {
    check(3472)
}
#[test]
fn suite_3473() {
    check(3473)
}
#[test]
fn suite_3474() {
    check(3474)
}
#[test]
fn suite_3475() {
    check(3475)
}
#[test]
fn suite_3476() {
    check(3476)
}
#[test]
fn suite_3477() {
    check(3477)
}
#[test]
fn suite_3478() {
    check(3478)
}
#[test]
fn suite_3479() {
    check(3479)
}
#[test]
fn suite_3480() {
    check(3480)
}
#[test]
fn suite_3481() {
    check(3481)
}
#[test]
fn suite_3482() {
    check(3482)
}
#[test]
fn suite_3483() {
    check(3483)
}
#[test]
fn suite_3484() {
    check(3484)
}
#[test]
fn suite_3485() {
    check(3485)
}
#[test]
fn suite_3486() {
    check(3486)
}
#[test]
fn suite_3487() {
    check(3487)
}
#[test]
fn suite_3488() {
    check(3488)
}
#[test]
fn suite_3489() {
    check(3489)
}
#[test]
fn suite_3490() {
    check(3490)
}
#[test]
fn suite_3491() {
    check(3491)
}
#[test]
fn suite_3492() {
    check(3492)
}
#[test]
fn suite_3493() {
    check(3493)
}
#[test]
fn suite_3494() {
    check(3494)
}
#[test]
fn suite_3495() {
    check(3495)
}
#[test]
fn suite_3496() {
    check(3496)
}
#[test]
fn suite_3497() {
    check(3497)
}
#[test]
fn suite_3498() {
    check(3498)
}
#[test]
fn suite_3499() {
    check(3499)
}
#[test]
fn suite_3500() {
    check(3500)
}
#[test]
fn suite_3501() {
    check(3501)
}
#[test]
fn suite_3502() {
    check(3502)
}
#[test]
fn suite_3503() {
    check(3503)
}
#[test]
fn suite_3504() {
    check(3504)
}
#[test]
fn suite_3505() {
    check(3505)
}
#[test]
fn suite_3506() {
    check(3506)
}
#[test]
fn suite_3507() {
    check(3507)
}
#[test]
fn suite_3508() {
    check(3508)
}
#[test]
fn suite_3509() {
    check(3509)
}
#[test]
fn suite_3510() {
    check(3510)
}
#[test]
fn suite_3511() {
    check(3511)
}
#[test]
fn suite_3512() {
    check(3512)
}
#[test]
fn suite_3513() {
    check(3513)
}
#[test]
fn suite_3514() {
    check(3514)
}
#[test]
fn suite_3515() {
    check(3515)
}
#[test]
fn suite_3516() {
    check(3516)
}
#[test]
fn suite_3517() {
    check(3517)
}
#[test]
fn suite_3518() {
    check(3518)
}
#[test]
fn suite_3519() {
    check(3519)
}
#[test]
fn suite_3520() {
    check(3520)
}
#[test]
fn suite_3521() {
    check(3521)
}
#[test]
fn suite_3522() {
    check(3522)
}
#[test]
fn suite_3523() {
    check(3523)
}
#[test]
fn suite_3524() {
    check(3524)
}
#[test]
fn suite_3525() {
    check(3525)
}
#[test]
fn suite_3526() {
    check(3526)
}
#[test]
fn suite_3527() {
    check(3527)
}
#[test]
fn suite_3528() {
    check(3528)
}
#[test]
fn suite_3529() {
    check(3529)
}
#[test]
fn suite_3530() {
    check(3530)
}
#[test]
fn suite_3531() {
    check(3531)
}
#[test]
fn suite_3532() {
    check(3532)
}
#[test]
fn suite_3533() {
    check(3533)
}
#[test]
fn suite_3534() {
    check(3534)
}
#[test]
fn suite_3535() {
    check(3535)
}
#[test]
fn suite_3536() {
    check(3536)
}
#[test]
fn suite_3537() {
    check(3537)
}
#[test]
fn suite_3538() {
    check(3538)
}
#[test]
fn suite_3539() {
    check(3539)
}
#[test]
fn suite_3540() {
    check(3540)
}
#[test]
fn suite_3541() {
    check(3541)
}
#[test]
fn suite_3542() {
    check(3542)
}
#[test]
fn suite_3543() {
    check(3543)
}
#[test]
fn suite_3544() {
    check(3544)
}
#[test]
fn suite_3545() {
    check(3545)
}
#[test]
fn suite_3546() {
    check(3546)
}
#[test]
fn suite_3547() {
    check(3547)
}
#[test]
fn suite_3548() {
    check(3548)
}
#[test]
fn suite_3549() {
    check(3549)
}
#[test]
fn suite_3550() {
    check(3550)
}
#[test]
fn suite_3551() {
    check(3551)
}
#[test]
fn suite_3552() {
    check(3552)
}
#[test]
fn suite_3553() {
    check(3553)
}
#[test]
fn suite_3554() {
    check(3554)
}
#[test]
fn suite_3555() {
    check(3555)
}
#[test]
fn suite_3556() {
    check(3556)
}
#[test]
fn suite_3557() {
    check(3557)
}
#[test]
fn suite_3558() {
    check(3558)
}
#[test]
fn suite_3559() {
    check(3559)
}
#[test]
fn suite_3560() {
    check(3560)
}
#[test]
fn suite_3561() {
    check(3561)
}
#[test]
fn suite_3562() {
    check(3562)
}
#[test]
fn suite_3563() {
    check(3563)
}
#[test]
fn suite_3564() {
    check(3564)
}
#[test]
fn suite_3565() {
    check(3565)
}
#[test]
fn suite_3566() {
    check(3566)
}
#[test]
fn suite_3567() {
    check(3567)
}
#[test]
fn suite_3568() {
    check(3568)
}
#[test]
fn suite_3569() {
    check(3569)
}
#[test]
fn suite_3570() {
    check(3570)
}
#[test]
fn suite_3571() {
    check(3571)
}
#[test]
fn suite_3572() {
    check(3572)
}
#[test]
fn suite_3573() {
    check(3573)
}
#[test]
fn suite_3574() {
    check(3574)
}
#[test]
fn suite_3575() {
    check(3575)
}
#[test]
fn suite_3576() {
    check(3576)
}
#[test]
fn suite_3577() {
    check(3577)
}
#[test]
fn suite_3578() {
    check(3578)
}
#[test]
fn suite_3579() {
    check(3579)
}
#[test]
fn suite_3580() {
    check(3580)
}
#[test]
fn suite_3581() {
    check(3581)
}
#[test]
fn suite_3582() {
    check(3582)
}
#[test]
fn suite_3583() {
    check(3583)
}
#[test]
fn suite_3584() {
    check(3584)
}
#[test]
fn suite_3585() {
    check(3585)
}
#[test]
fn suite_3586() {
    check(3586)
}
#[test]
fn suite_3587() {
    check(3587)
}
#[test]
fn suite_3588() {
    check(3588)
}
#[test]
fn suite_3589() {
    check(3589)
}
#[test]
fn suite_3590() {
    check(3590)
}
#[test]
fn suite_3591() {
    check(3591)
}
#[test]
fn suite_3592() {
    check(3592)
}
#[test]
fn suite_3593() {
    check(3593)
}
#[test]
fn suite_3594() {
    check(3594)
}
#[test]
fn suite_3595() {
    check(3595)
}
#[test]
fn suite_3596() {
    check(3596)
}
#[test]
fn suite_3597() {
    check(3597)
}
#[test]
fn suite_3598() {
    check(3598)
}
#[test]
fn suite_3599() {
    check(3599)
}
#[test]
fn suite_3600() {
    check(3600)
}
#[test]
fn suite_3601() {
    check(3601)
}
#[test]
fn suite_3602() {
    check(3602)
}
#[test]
fn suite_3603() {
    check(3603)
}
#[test]
fn suite_3604() {
    check(3604)
}
#[test]
fn suite_3605() {
    check(3605)
}
#[test]
fn suite_3606() {
    check(3606)
}
#[test]
fn suite_3607() {
    check(3607)
}
#[test]
fn suite_3608() {
    check(3608)
}
#[test]
fn suite_3609() {
    check(3609)
}
#[test]
fn suite_3610() {
    check(3610)
}
#[test]
fn suite_3611() {
    check(3611)
}
#[test]
fn suite_3612() {
    check(3612)
}
#[test]
fn suite_3613() {
    check(3613)
}
#[test]
fn suite_3614() {
    check(3614)
}
#[test]
fn suite_3615() {
    check(3615)
}
#[test]
fn suite_3616() {
    check(3616)
}
#[test]
fn suite_3617() {
    check(3617)
}
#[test]
fn suite_3618() {
    check(3618)
}
#[test]
fn suite_3619() {
    check(3619)
}
#[test]
fn suite_3620() {
    check(3620)
}
#[test]
fn suite_3621() {
    check(3621)
}
#[test]
fn suite_3622() {
    check(3622)
}
#[test]
fn suite_3623() {
    check(3623)
}
#[test]
fn suite_3624() {
    check(3624)
}
#[test]
fn suite_3625() {
    check(3625)
}
#[test]
fn suite_3626() {
    check(3626)
}
#[test]
fn suite_3627() {
    check(3627)
}
#[test]
fn suite_3628() {
    check(3628)
}
#[test]
fn suite_3629() {
    check(3629)
}
#[test]
fn suite_3630() {
    check(3630)
}
#[test]
fn suite_3631() {
    check(3631)
}
#[test]
fn suite_3632() {
    check(3632)
}
#[test]
fn suite_3633() {
    check(3633)
}
#[test]
fn suite_3634() {
    check(3634)
}
#[test]
fn suite_3635() {
    check(3635)
}
#[test]
fn suite_3636() {
    check(3636)
}
#[test]
fn suite_3637() {
    check(3637)
}
#[test]
fn suite_3638() {
    check(3638)
}
#[test]
fn suite_3639() {
    check(3639)
}
#[test]
fn suite_3640() {
    check(3640)
}
#[test]
fn suite_3641() {
    check(3641)
}
#[test]
fn suite_3642() {
    check(3642)
}
#[test]
fn suite_3643() {
    check(3643)
}
#[test]
fn suite_3644() {
    check(3644)
}
#[test]
fn suite_3645() {
    check(3645)
}
#[test]
fn suite_3646() {
    check(3646)
}
#[test]
fn suite_3647() {
    check(3647)
}
#[test]
fn suite_3648() {
    check(3648)
}
#[test]
fn suite_3649() {
    check(3649)
}
#[test]
fn suite_3650() {
    check(3650)
}
#[test]
fn suite_3651() {
    check(3651)
}
#[test]
fn suite_3652() {
    check(3652)
}
#[test]
fn suite_3653() {
    check(3653)
}
#[test]
fn suite_3654() {
    check(3654)
}
#[test]
fn suite_3655() {
    check(3655)
}
#[test]
fn suite_3656() {
    check(3656)
}
#[test]
fn suite_3657() {
    check(3657)
}
#[test]
fn suite_3658() {
    check(3658)
}
#[test]
fn suite_3659() {
    check(3659)
}
#[test]
fn suite_3660() {
    check(3660)
}
#[test]
fn suite_3661() {
    check(3661)
}
#[test]
fn suite_3662() {
    check(3662)
}
#[test]
fn suite_3663() {
    check(3663)
}
#[test]
fn suite_3664() {
    check(3664)
}
#[test]
fn suite_3665() {
    check(3665)
}
#[test]
fn suite_3666() {
    check(3666)
}
#[test]
fn suite_3667() {
    check(3667)
}
#[test]
fn suite_3668() {
    check(3668)
}
#[test]
fn suite_3669() {
    check(3669)
}
#[test]
fn suite_3670() {
    check(3670)
}
#[test]
fn suite_3671() {
    check(3671)
}
#[test]
fn suite_3672() {
    check(3672)
}
#[test]
fn suite_3673() {
    check(3673)
}
#[test]
fn suite_3674() {
    check(3674)
}
#[test]
fn suite_3675() {
    check(3675)
}
#[test]
fn suite_3676() {
    check(3676)
}
#[test]
fn suite_3677() {
    check(3677)
}
#[test]
fn suite_3678() {
    check(3678)
}
#[test]
fn suite_3679() {
    check(3679)
}
#[test]
fn suite_3680() {
    check(3680)
}
#[test]
fn suite_3681() {
    check(3681)
}
#[test]
fn suite_3682() {
    check(3682)
}
#[test]
fn suite_3683() {
    check(3683)
}
#[test]
fn suite_3684() {
    check(3684)
}
#[test]
fn suite_3685() {
    check(3685)
}
#[test]
fn suite_3686() {
    check(3686)
}
#[test]
fn suite_3687() {
    check(3687)
}
#[test]
fn suite_3688() {
    check(3688)
}
#[test]
fn suite_3689() {
    check(3689)
}
#[test]
fn suite_3690() {
    check(3690)
}
#[test]
fn suite_3691() {
    check(3691)
}
#[test]
fn suite_3692() {
    check(3692)
}
#[test]
fn suite_3693() {
    check(3693)
}
#[test]
fn suite_3694() {
    check(3694)
}
#[test]
fn suite_3695() {
    check(3695)
}
#[test]
fn suite_3696() {
    check(3696)
}
#[test]
fn suite_3697() {
    check(3697)
}
#[test]
fn suite_3698() {
    check(3698)
}
#[test]
fn suite_3699() {
    check(3699)
}
#[test]
fn suite_3700() {
    check(3700)
}
#[test]
fn suite_3701() {
    check(3701)
}
#[test]
fn suite_3702() {
    check(3702)
}
#[test]
fn suite_3703() {
    check(3703)
}
#[test]
fn suite_3704() {
    check(3704)
}
#[test]
fn suite_3705() {
    check(3705)
}
#[test]
fn suite_3706() {
    check(3706)
}
#[test]
fn suite_3707() {
    check(3707)
}
#[test]
fn suite_3708() {
    check(3708)
}
#[test]
fn suite_3709() {
    check(3709)
}
#[test]
fn suite_3710() {
    check(3710)
}
#[test]
fn suite_3711() {
    check(3711)
}
#[test]
fn suite_3712() {
    check(3712)
}
#[test]
fn suite_3713() {
    check(3713)
}
#[test]
fn suite_3714() {
    check(3714)
}
#[test]
fn suite_3715() {
    check(3715)
}
#[test]
fn suite_3716() {
    check(3716)
}
#[test]
fn suite_3717() {
    check(3717)
}
#[test]
fn suite_3718() {
    check(3718)
}
#[test]
fn suite_3719() {
    check(3719)
}
#[test]
fn suite_3720() {
    check(3720)
}
#[test]
fn suite_3721() {
    check(3721)
}
#[test]
fn suite_3722() {
    check(3722)
}
#[test]
fn suite_3723() {
    check(3723)
}
#[test]
fn suite_3724() {
    check(3724)
}
#[test]
fn suite_3725() {
    check(3725)
}
#[test]
fn suite_3726() {
    check(3726)
}
#[test]
fn suite_3727() {
    check(3727)
}
#[test]
fn suite_3728() {
    check(3728)
}
#[test]
fn suite_3729() {
    check(3729)
}
#[test]
fn suite_3730() {
    check(3730)
}
#[test]
fn suite_3731() {
    check(3731)
}
#[test]
fn suite_3732() {
    check(3732)
}
#[test]
fn suite_3733() {
    check(3733)
}
#[test]
fn suite_3734() {
    check(3734)
}
#[test]
fn suite_3735() {
    check(3735)
}
#[test]
fn suite_3736() {
    check(3736)
}
#[test]
fn suite_3737() {
    check(3737)
}
#[test]
fn suite_3738() {
    check(3738)
}
#[test]
fn suite_3739() {
    check(3739)
}
#[test]
fn suite_3740() {
    check(3740)
}
#[test]
fn suite_3741() {
    check(3741)
}
#[test]
fn suite_3742() {
    check(3742)
}
#[test]
fn suite_3743() {
    check(3743)
}
#[test]
fn suite_3744() {
    check(3744)
}
#[test]
fn suite_3745() {
    check(3745)
}
#[test]
fn suite_3746() {
    check(3746)
}
#[test]
fn suite_3747() {
    check(3747)
}
#[test]
fn suite_3748() {
    check(3748)
}
#[test]
fn suite_3749() {
    check(3749)
}
#[test]
fn suite_3750() {
    check(3750)
}
#[test]
fn suite_3751() {
    check(3751)
}
#[test]
fn suite_3752() {
    check(3752)
}
#[test]
fn suite_3753() {
    check(3753)
}
#[test]
fn suite_3754() {
    check(3754)
}
#[test]
fn suite_3755() {
    check(3755)
}
#[test]
fn suite_3756() {
    check(3756)
}
#[test]
fn suite_3757() {
    check(3757)
}
#[test]
fn suite_3758() {
    check(3758)
}
#[test]
fn suite_3759() {
    check(3759)
}
#[test]
fn suite_3760() {
    check(3760)
}
#[test]
fn suite_3761() {
    check(3761)
}
#[test]
fn suite_3762() {
    check(3762)
}
#[test]
fn suite_3763() {
    check(3763)
}
#[test]
fn suite_3764() {
    check(3764)
}
#[test]
fn suite_3765() {
    check(3765)
}
#[test]
fn suite_3766() {
    check(3766)
}
#[test]
fn suite_3767() {
    check(3767)
}
#[test]
fn suite_3768() {
    check(3768)
}
#[test]
fn suite_3769() {
    check(3769)
}
#[test]
fn suite_3770() {
    check(3770)
}
#[test]
fn suite_3771() {
    check(3771)
}
#[test]
fn suite_3772() {
    check(3772)
}
#[test]
fn suite_3773() {
    check(3773)
}
#[test]
fn suite_3774() {
    check(3774)
}
#[test]
fn suite_3775() {
    check(3775)
}
#[test]
fn suite_3776() {
    check(3776)
}
#[test]
fn suite_3777() {
    check(3777)
}
#[test]
fn suite_3778() {
    check(3778)
}
#[test]
fn suite_3779() {
    check(3779)
}
#[test]
fn suite_3780() {
    check(3780)
}
#[test]
fn suite_3781() {
    check(3781)
}
#[test]
fn suite_3782() {
    check(3782)
}
#[test]
fn suite_3783() {
    check(3783)
}
#[test]
fn suite_3784() {
    check(3784)
}
#[test]
fn suite_3785() {
    check(3785)
}
#[test]
fn suite_3786() {
    check(3786)
}
#[test]
fn suite_3787() {
    check(3787)
}
#[test]
fn suite_3788() {
    check(3788)
}
#[test]
fn suite_3789() {
    check(3789)
}
#[test]
fn suite_3790() {
    check(3790)
}
#[test]
fn suite_3791() {
    check(3791)
}
#[test]
fn suite_3792() {
    check(3792)
}
#[test]
fn suite_3793() {
    check(3793)
}
#[test]
fn suite_3794() {
    check(3794)
}
#[test]
fn suite_3795() {
    check(3795)
}
#[test]
fn suite_3796() {
    check(3796)
}
#[test]
fn suite_3797() {
    check(3797)
}
#[test]
fn suite_3798() {
    check(3798)
}
#[test]
fn suite_3799() {
    check(3799)
}
#[test]
fn suite_3800() {
    check(3800)
}
#[test]
fn suite_3801() {
    check(3801)
}
#[test]
fn suite_3802() {
    check(3802)
}
#[test]
fn suite_3803() {
    check(3803)
}
#[test]
fn suite_3804() {
    check(3804)
}
#[test]
fn suite_3805() {
    check(3805)
}
#[test]
fn suite_3806() {
    check(3806)
}
#[test]
fn suite_3807() {
    check(3807)
}
#[test]
fn suite_3808() {
    check(3808)
}
#[test]
fn suite_3809() {
    check(3809)
}
#[test]
fn suite_3810() {
    check(3810)
}
#[test]
fn suite_3811() {
    check(3811)
}
#[test]
fn suite_3812() {
    check(3812)
}
#[test]
fn suite_3813() {
    check(3813)
}
#[test]
fn suite_3814() {
    check(3814)
}
#[test]
fn suite_3815() {
    check(3815)
}
#[test]
fn suite_3816() {
    check(3816)
}
#[test]
fn suite_3817() {
    check(3817)
}
#[test]
fn suite_3818() {
    check(3818)
}
#[test]
fn suite_3819() {
    check(3819)
}
#[test]
fn suite_3820() {
    check(3820)
}
#[test]
fn suite_3821() {
    check(3821)
}
#[test]
fn suite_3822() {
    check(3822)
}
#[test]
fn suite_3823() {
    check(3823)
}
#[test]
fn suite_3824() {
    check(3824)
}
#[test]
fn suite_3825() {
    check(3825)
}
#[test]
fn suite_3826() {
    check(3826)
}
#[test]
fn suite_3827() {
    check(3827)
}
#[test]
fn suite_3828() {
    check(3828)
}
#[test]
fn suite_3829() {
    check(3829)
}
#[test]
fn suite_3830() {
    check(3830)
}
#[test]
fn suite_3831() {
    check(3831)
}
#[test]
fn suite_3832() {
    check(3832)
}
#[test]
fn suite_3833() {
    check(3833)
}
#[test]
fn suite_3834() {
    check(3834)
}
#[test]
fn suite_3835() {
    check(3835)
}
#[test]
fn suite_3836() {
    check(3836)
}
#[test]
fn suite_3837() {
    check(3837)
}
#[test]
fn suite_3838() {
    check(3838)
}
#[test]
fn suite_3839() {
    check(3839)
}
#[test]
fn suite_3840() {
    check(3840)
}
#[test]
fn suite_3841() {
    check(3841)
}
#[test]
fn suite_3842() {
    check(3842)
}
#[test]
fn suite_3843() {
    check(3843)
}
#[test]
fn suite_3844() {
    check(3844)
}
#[test]
fn suite_3845() {
    check(3845)
}
#[test]
fn suite_3846() {
    check(3846)
}
#[test]
fn suite_3847() {
    check(3847)
}
#[test]
fn suite_3848() {
    check(3848)
}
#[test]
fn suite_3849() {
    check(3849)
}
#[test]
fn suite_3850() {
    check(3850)
}
#[test]
fn suite_3851() {
    check(3851)
}
#[test]
fn suite_3852() {
    check(3852)
}
#[test]
fn suite_3853() {
    check(3853)
}
#[test]
fn suite_3854() {
    check(3854)
}
#[test]
fn suite_3855() {
    check(3855)
}
#[test]
fn suite_3856() {
    check(3856)
}
#[test]
fn suite_3857() {
    check(3857)
}
#[test]
fn suite_3858() {
    check(3858)
}
#[test]
fn suite_3859() {
    check(3859)
}
#[test]
fn suite_3860() {
    check(3860)
}
#[test]
fn suite_3861() {
    check(3861)
}
#[test]
fn suite_3862() {
    check(3862)
}
#[test]
fn suite_3863() {
    check(3863)
}
#[test]
fn suite_3864() {
    check(3864)
}
#[test]
fn suite_3865() {
    check(3865)
}
#[test]
fn suite_3866() {
    check(3866)
}
#[test]
fn suite_3867() {
    check(3867)
}
#[test]
fn suite_3868() {
    check(3868)
}
#[test]
fn suite_3869() {
    check(3869)
}
#[test]
fn suite_3870() {
    check(3870)
}
#[test]
fn suite_3871() {
    check(3871)
}
#[test]
fn suite_3872() {
    check(3872)
}
#[test]
fn suite_3873() {
    check(3873)
}
#[test]
fn suite_3874() {
    check(3874)
}
#[test]
fn suite_3875() {
    check(3875)
}
#[test]
fn suite_3876() {
    check(3876)
}
#[test]
fn suite_3877() {
    check(3877)
}
#[test]
fn suite_3878() {
    check(3878)
}
#[test]
fn suite_3879() {
    check(3879)
}
#[test]
fn suite_3880() {
    check(3880)
}
#[test]
fn suite_3881() {
    check(3881)
}
#[test]
fn suite_3882() {
    check(3882)
}
#[test]
fn suite_3883() {
    check(3883)
}
#[test]
fn suite_3884() {
    check(3884)
}
#[test]
fn suite_3885() {
    check(3885)
}
#[test]
fn suite_3886() {
    check(3886)
}
#[test]
fn suite_3887() {
    check(3887)
}
#[test]
fn suite_3888() {
    check(3888)
}
#[test]
fn suite_3889() {
    check(3889)
}
#[test]
fn suite_3890() {
    check(3890)
}
#[test]
fn suite_3891() {
    check(3891)
}
#[test]
fn suite_3892() {
    check(3892)
}
#[test]
fn suite_3893() {
    check(3893)
}
#[test]
fn suite_3894() {
    check(3894)
}
#[test]
fn suite_3895() {
    check(3895)
}
#[test]
fn suite_3896() {
    check(3896)
}
#[test]
fn suite_3897() {
    check(3897)
}
#[test]
fn suite_3898() {
    check(3898)
}
#[test]
fn suite_3899() {
    check(3899)
}
#[test]
fn suite_3900() {
    check(3900)
}
#[test]
fn suite_3901() {
    check(3901)
}
#[test]
fn suite_3902() {
    check(3902)
}
#[test]
fn suite_3903() {
    check(3903)
}
#[test]
fn suite_3904() {
    check(3904)
}
#[test]
fn suite_3905() {
    check(3905)
}
#[test]
fn suite_3906() {
    check(3906)
}
#[test]
fn suite_3907() {
    check(3907)
}
#[test]
fn suite_3908() {
    check(3908)
}
#[test]
fn suite_3909() {
    check(3909)
}
#[test]
fn suite_3910() {
    check(3910)
}
#[test]
fn suite_3911() {
    check(3911)
}
#[test]
fn suite_3912() {
    check(3912)
}
#[test]
fn suite_3913() {
    check(3913)
}
#[test]
fn suite_3914() {
    check(3914)
}
#[test]
fn suite_3915() {
    check(3915)
}
#[test]
fn suite_3916() {
    check(3916)
}
#[test]
fn suite_3917() {
    check(3917)
}
#[test]
fn suite_3918() {
    check(3918)
}
#[test]
fn suite_3919() {
    check(3919)
}
#[test]
fn suite_3920() {
    check(3920)
}
#[test]
fn suite_3921() {
    check(3921)
}
#[test]
fn suite_3922() {
    check(3922)
}
#[test]
fn suite_3923() {
    check(3923)
}
#[test]
fn suite_3924() {
    check(3924)
}
#[test]
fn suite_3925() {
    check(3925)
}
#[test]
fn suite_3926() {
    check(3926)
}
#[test]
fn suite_3927() {
    check(3927)
}
#[test]
fn suite_3928() {
    check(3928)
}
#[test]
fn suite_3929() {
    check(3929)
}
#[test]
fn suite_3930() {
    check(3930)
}
#[test]
fn suite_3931() {
    check(3931)
}
#[test]
fn suite_3932() {
    check(3932)
}
#[test]
fn suite_3933() {
    check(3933)
}
#[test]
fn suite_3934() {
    check(3934)
}
#[test]
fn suite_3935() {
    check(3935)
}
#[test]
fn suite_3936() {
    check(3936)
}
#[test]
fn suite_3937() {
    check(3937)
}
#[test]
fn suite_3938() {
    check(3938)
}
#[test]
fn suite_3939() {
    check(3939)
}
#[test]
fn suite_3940() {
    check(3940)
}
#[test]
fn suite_3941() {
    check(3941)
}
#[test]
fn suite_3942() {
    check(3942)
}
#[test]
fn suite_3943() {
    check(3943)
}
#[test]
fn suite_3944() {
    check(3944)
}
#[test]
fn suite_3945() {
    check(3945)
}
#[test]
fn suite_3946() {
    check(3946)
}
#[test]
fn suite_3947() {
    check(3947)
}
#[test]
fn suite_3948() {
    check(3948)
}
#[test]
fn suite_3949() {
    check(3949)
}
#[test]
fn suite_3950() {
    check(3950)
}
#[test]
fn suite_3951() {
    check(3951)
}
#[test]
fn suite_3952() {
    check(3952)
}
#[test]
fn suite_3953() {
    check(3953)
}
#[test]
fn suite_3954() {
    check(3954)
}
#[test]
fn suite_3955() {
    check(3955)
}
#[test]
fn suite_3956() {
    check(3956)
}
#[test]
fn suite_3957() {
    check(3957)
}
#[test]
fn suite_3958() {
    check(3958)
}
#[test]
fn suite_3959() {
    check(3959)
}
#[test]
fn suite_3960() {
    check(3960)
}
#[test]
fn suite_3961() {
    check(3961)
}
#[test]
fn suite_3962() {
    check(3962)
}
#[test]
fn suite_3963() {
    check(3963)
}
#[test]
fn suite_3964() {
    check(3964)
}
#[test]
fn suite_3965() {
    check(3965)
}
#[test]
fn suite_3966() {
    check(3966)
}
#[test]
fn suite_3967() {
    check(3967)
}
#[test]
fn suite_3968() {
    check(3968)
}
#[test]
fn suite_3969() {
    check(3969)
}
#[test]
fn suite_3970() {
    check(3970)
}
#[test]
fn suite_3971() {
    check(3971)
}
#[test]
fn suite_3972() {
    check(3972)
}
#[test]
fn suite_3973() {
    check(3973)
}
#[test]
fn suite_3974() {
    check(3974)
}
#[test]
fn suite_3975() {
    check(3975)
}
#[test]
fn suite_3976() {
    check(3976)
}
#[test]
fn suite_3977() {
    check(3977)
}
#[test]
fn suite_3978() {
    check(3978)
}
#[test]
fn suite_3979() {
    check(3979)
}
#[test]
fn suite_3980() {
    check(3980)
}
#[test]
fn suite_3981() {
    check(3981)
}
#[test]
fn suite_3982() {
    check(3982)
}
#[test]
fn suite_3983() {
    check(3983)
}
#[test]
fn suite_3984() {
    check(3984)
}
#[test]
fn suite_3985() {
    check(3985)
}
#[test]
fn suite_3986() {
    check(3986)
}
#[test]
fn suite_3987() {
    check(3987)
}
#[test]
fn suite_3988() {
    check(3988)
}
#[test]
fn suite_3989() {
    check(3989)
}
#[test]
fn suite_3990() {
    check(3990)
}
#[test]
fn suite_3991() {
    check(3991)
}
#[test]
fn suite_3992() {
    check(3992)
}
#[test]
fn suite_3993() {
    check(3993)
}
#[test]
fn suite_3994() {
    check(3994)
}
#[test]
fn suite_3995() {
    check(3995)
}
#[test]
fn suite_3996() {
    check(3996)
}
#[test]
fn suite_3997() {
    check(3997)
}
#[test]
fn suite_3998() {
    check(3998)
}
#[test]
fn suite_3999() {
    check(3999)
}
#[test]
fn suite_4000() {
    check(4000)
}
#[test]
fn suite_4001() {
    check(4001)
}
#[test]
fn suite_4002() {
    check(4002)
}
#[test]
fn suite_4003() {
    check(4003)
}
#[test]
fn suite_4004() {
    check(4004)
}
#[test]
fn suite_4005() {
    check(4005)
}
#[test]
fn suite_4006() {
    check(4006)
}
#[test]
fn suite_4007() {
    check(4007)
}
#[test]
fn suite_4008() {
    check(4008)
}
#[test]
fn suite_4009() {
    check(4009)
}
#[test]
fn suite_4010() {
    check(4010)
}
#[test]
fn suite_4011() {
    check(4011)
}
#[test]
fn suite_4012() {
    check(4012)
}
#[test]
fn suite_4013() {
    check(4013)
}
#[test]
fn suite_4014() {
    check(4014)
}
#[test]
fn suite_4015() {
    check(4015)
}
#[test]
fn suite_4016() {
    check(4016)
}
#[test]
fn suite_4017() {
    check(4017)
}
#[test]
fn suite_4018() {
    check(4018)
}
#[test]
fn suite_4019() {
    check(4019)
}
#[test]
fn suite_4020() {
    check(4020)
}
#[test]
fn suite_4021() {
    check(4021)
}
#[test]
fn suite_4022() {
    check(4022)
}
#[test]
fn suite_4023() {
    check(4023)
}
#[test]
fn suite_4024() {
    check(4024)
}
#[test]
fn suite_4025() {
    check(4025)
}
#[test]
fn suite_4026() {
    check(4026)
}
#[test]
fn suite_4027() {
    check(4027)
}
#[test]
fn suite_4028() {
    check(4028)
}
#[test]
fn suite_4029() {
    check(4029)
}
#[test]
fn suite_4030() {
    check(4030)
}
#[test]
fn suite_4031() {
    check(4031)
}
#[test]
fn suite_4032() {
    check(4032)
}
#[test]
fn suite_4033() {
    check(4033)
}
#[test]
fn suite_4034() {
    check(4034)
}
#[test]
fn suite_4035() {
    check(4035)
}
#[test]
fn suite_4036() {
    check(4036)
}
#[test]
fn suite_4037() {
    check(4037)
}
#[test]
fn suite_4038() {
    check(4038)
}
#[test]
fn suite_4039() {
    check(4039)
}
#[test]
fn suite_4040() {
    check(4040)
}
#[test]
fn suite_4041() {
    check(4041)
}
#[test]
fn suite_4042() {
    check(4042)
}
#[test]
fn suite_4043() {
    check(4043)
}
#[test]
fn suite_4044() {
    check(4044)
}
#[test]
fn suite_4045() {
    check(4045)
}
#[test]
fn suite_4046() {
    check(4046)
}
#[test]
fn suite_4047() {
    check(4047)
}
#[test]
fn suite_4048() {
    check(4048)
}
#[test]
fn suite_4049() {
    check(4049)
}
#[test]
fn suite_4050() {
    check(4050)
}
#[test]
fn suite_4051() {
    check(4051)
}
#[test]
fn suite_4052() {
    check(4052)
}
#[test]
fn suite_4053() {
    check(4053)
}
#[test]
fn suite_4054() {
    check(4054)
}
#[test]
fn suite_4055() {
    check(4055)
}
#[test]
fn suite_4056() {
    check(4056)
}
#[test]
fn suite_4057() {
    check(4057)
}
#[test]
fn suite_4058() {
    check(4058)
}
#[test]
fn suite_4059() {
    check(4059)
}
#[test]
fn suite_4060() {
    check(4060)
}
#[test]
fn suite_4061() {
    check(4061)
}
#[test]
fn suite_4062() {
    check(4062)
}
#[test]
fn suite_4063() {
    check(4063)
}
#[test]
fn suite_4064() {
    check(4064)
}
#[test]
fn suite_4065() {
    check(4065)
}
#[test]
fn suite_4066() {
    check(4066)
}
#[test]
fn suite_4067() {
    check(4067)
}
#[test]
fn suite_4068() {
    check(4068)
}
#[test]
fn suite_4069() {
    check(4069)
}
#[test]
fn suite_4070() {
    check(4070)
}
#[test]
fn suite_4071() {
    check(4071)
}
#[test]
fn suite_4072() {
    check(4072)
}
#[test]
fn suite_4073() {
    check(4073)
}
#[test]
fn suite_4074() {
    check(4074)
}
#[test]
fn suite_4075() {
    check(4075)
}
#[test]
fn suite_4076() {
    check(4076)
}
#[test]
fn suite_4077() {
    check(4077)
}
#[test]
fn suite_4078() {
    check(4078)
}
#[test]
fn suite_4079() {
    check(4079)
}
#[test]
fn suite_4080() {
    check(4080)
}
#[test]
fn suite_4081() {
    check(4081)
}
#[test]
fn suite_4082() {
    check(4082)
}
#[test]
fn suite_4083() {
    check(4083)
}
#[test]
fn suite_4084() {
    check(4084)
}
#[test]
fn suite_4085() {
    check(4085)
}
#[test]
fn suite_4086() {
    check(4086)
}
#[test]
fn suite_4087() {
    check(4087)
}
#[test]
fn suite_4088() {
    check(4088)
}
#[test]
fn suite_4089() {
    check(4089)
}
#[test]
fn suite_4090() {
    check(4090)
}
#[test]
fn suite_4091() {
    check(4091)
}
#[test]
fn suite_4092() {
    check(4092)
}
#[test]
fn suite_4093() {
    check(4093)
}
#[test]
fn suite_4094() {
    check(4094)
}
#[test]
fn suite_4095() {
    check(4095)
}
