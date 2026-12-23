package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Sht qw(
    spin_column spin_column_f32 spin_value spin_value_f32
    equal_area_rings equal_area_rings_f32 spin_scratch_len spin_scratch_len_f32
    equal_area_pixels equal_area_pixels_f32 spin_coefficient_index spin_coefficient_index_f32
    spin_synthesis spin_synthesis_f32 spin_analysis spin_analysis_f32
    spin_analysis_refined spin_analysis_refined_f32 spin_synthesis_u spin_synthesis_u_f32
    spin_analysis_u spin_analysis_u_f32 ring_weights ring_weights_f32
    coefficient_index coefficient_index_f32 synthesis_at synthesis_at_f32
    synthesis synthesis_f32 analysis analysis_f32 synthesis_u synthesis_u_f32
    analysis_u analysis_u_f32
);

# Run from the repository root (prove perl/t) or from perl/ (prove t).
my $base = -e 'perl/MANIFEST' ? 'perl/' : q{};

# The expected values come from one run of the Rust functions of the ricemath-sht crate
# (generic over f64 and f32) with the inputs below. A float is its IEEE bits in
# big-endian hexadecimal: 16 digits for f64, 8 digits for f32. A size is a decimal number.
my %EXPECT = (
    analysis => [
        [
            'bfdc5bf891b4ef70', '0000000000000000', 'bffc5bf891b4ef6c', '0000000000000000',
            '3fdc5bf891b4ef6c', 'bfdc5bf891b4ef6c',
        ],
        [
            '400544fa6d47b38f', '0000000000000000', 'c00a6c141e566995', '0000000000000000',
            'bcd0000000000000', '0000000000000000', '3fdba4058fdc8c63', 'bfe305a778c4e667',
            '3cb0000000000000', 'bca8000000000000', 'bfd9e36a9c593d09', '3fc0d2c19b748f40',
        ],
    ],
    analysis_f32 => [
        [
            'bee2dfc8', '00000000', 'bfe2dfc4', '00000000',
            '3ee2dfc5', 'bee2dfc6',
        ],
        [
            '402a27d4', '00000000', 'c05360a3', '00000000',
            '34800000', '00000000', '3edd2026', 'bf182d3d',
            '33e00000', 'b2800000', 'becf1b58', '3e069613',
        ],
    ],
    analysis_u => [
        [
            'bfdc5bf891b4ef70', '0000000000000000', 'bffc5bf891b4ef6c', '0000000000000000',
            '3fdc5bf891b4ef6c', 'bfdc5bf891b4ef6c', '3f9015bf9217271e', '0000000000000000',
            '0000000000000000', '3f9015bf9217271c', '0000000000000000', '0000000000000000',
            '3f8015bf9217271c', '3f8015bf9217271c', '0000000000000000',
        ],
        [
            '400544fa6d47b38f', '0000000000000000', 'c00a6c141e566995', '0000000000000000',
            'bcd0000000000000', '0000000000000000', '3fdba4058fdc8c63', 'bfe305a778c4e667',
            '3cb0000000000000', 'bca8000000000000', 'bfd9e36a9c593d09', '3fc0d2c19b748f40',
            '3f8c6d550ad58198', '0000000000000000', '0000000000000000', '3f8872fa3a37ac0a',
            '0000000000000000', '0000000000000000', '3f8d6bebbefcf6fc', '0000000000000000',
            '0000000000000000', '3f7c064c240c0437', '3f80675c611e6a41', '3f2a03f4aa75d3b4',
            '3f76bdaedd263d15', '3f7a284597491aff', '3f22951c79c1e04a', '3f7d898edb0df7c0',
            '3f81239d13d8a091', 'bf4d84cadea210a0',
        ],
    ],
    analysis_u_f32 => [
        [
            'bee2dfc8', '00000000', 'bfe2dfc4', '00000000',
            '3ee2dfc5', 'bee2dfc6', '3c80adff', '00000000',
            '00000000', '3c80adfd', '00000000', '00000000',
            '3c00adff', '3c00adff', '00000000',
        ],
        [
            '402a27d4', '00000000', 'c05360a3', '00000000',
            '34800000', '00000000', '3edd2026', 'bf182d3d',
            '33e00000', 'b2800000', 'becf1b58', '3e069613',
            '3c636aac', '00000000', '00000000', '3c4397d5',
            '00000000', '00000000', '3c6b5f62', '00000000',
            '00000000', '3be03263', '3c033ae5', '39501fcc',
            '3bb5ed79', '3bd14232', '3914a907', '3bec4c77',
            '3c091cea', 'ba6c2664',
        ],
    ],
    coefficient_index => [
        [
            '4',
        ],
        [
            '2',
        ],
    ],
    coefficient_index_f32 => [
        [
            '4',
        ],
        [
            '2',
        ],
    ],
    equal_area_pixels => [
        [
            '12',
        ],
        [
            '48',
        ],
    ],
    equal_area_pixels_f32 => [
        [
            '12',
        ],
        [
            '48',
        ],
    ],
    equal_area_rings => [
        [
            '3fe5555555555555', '4010000000000000', '3fe921fb54442d18', '0000000000000000',
            '4010000000000000', '0000000000000000', 'bfe5555555555555', '4010000000000000',
            '3fe921fb54442d18',
        ],
        [
            '3fed555555555555', '4010000000000000', '3fe921fb54442d18', '3fe5555555555555',
            '4020000000000000', '3fd921fb54442d18', '3fd5555555555555', '4020000000000000',
            '0000000000000000', '0000000000000000', '4020000000000000', '3fd921fb54442d18',
            'bfd5555555555555', '4020000000000000', '0000000000000000', 'bfe5555555555555',
            '4020000000000000', '3fd921fb54442d18', 'bfed555555555555', '4010000000000000',
            '3fe921fb54442d18',
        ],
    ],
    equal_area_rings_f32 => [
        [
            '3f2aaaab', '40800000', '3f490fdb', '00000000',
            '40800000', '00000000', 'bf2aaaab', '40800000',
            '3f490fdb',
        ],
        [
            '3f6aaaab', '40800000', '3f490fdb', '3f2aaaab',
            '41000000', '3ec90fdb', '3eaaaaab', '41000000',
            '00000000', '00000000', '41000000', '3ec90fdb',
            'beaaaaab', '41000000', '00000000', 'bf2aaaab',
            '41000000', '3ec90fdb', 'bf6aaaab', '40800000',
            '3f490fdb',
        ],
    ],
    ring_weights => [
        [
            '3ff0000000000000', '3fe0000000000001', 'bfdffffffffffffc', 'bff0000000000000',
            '3fbc71c71c71c71c', '3fec71c71c71c71c', '3fec71c71c71c71f', '3fbc71c71c71c71c',
        ],
        [
            '3fee6f0e134454ff', '3fe2cf2304755a5e', '3c91a62633145c07', 'bfe2cf2304755a5d',
            'bfee6f0e134454ff', '3fc579daf492d47e', '3fe0d152a5d7e110', '3fe3a06d3a06d3a0',
            '3fe0d152a5d7e110', '3fc579daf492d481',
        ],
    ],
    ring_weights_f32 => [
        [
            '3f800000', '3f000000', 'bf000000', 'bf800000',
            '3de38e39', '3f638e39', '3f638e39', '3de38e39',
        ],
        [
            '3f737871', '3f167918', '248d3132', 'bf167918',
            'bf737871', '3e2bced8', '3f068a95', '3f1d036a',
            '3f068a95', '3e2bced8',
        ],
    ],
    spin_analysis => [
        [
            'bfa7f3263f8bfa79', '3fcc591ef3420b9d', '0000000000000000', '0000000000000000',
            '3fc711b7fc80bba6', '3fefb85cfb310204', '3fc3160639130a21', 'bfc5cc809eaa05db',
        ],
        [
            '3fa5a2b9a210099f', 'bfc68f9ea5a033bd', '0000000000000000', '0000000000000000',
            'bfc09a6e7f240172', '3fda91534dec885d', '0000000000000000', '0000000000000000',
            '0000000000000000', '0000000000000000', '40183cdc725b97d9', '400ec9d9c1b29e4b',
            '0000000000000000', '0000000000000000', '3fd045ee4b659fe1', 'bfd694f7c802b8c7',
            'bfbd9b5fbec85005', '3fc1dd1dea3020e3',
        ],
    ],
    spin_analysis_f32 => [
        [
            'bd3f9933', '3e62c8f7', '00000000', '00000000',
            '3e388dc1', '3f7dc2e8', '3e18b031', 'be2e6405',
        ],
        [
            '3d2d15cf', 'be347cf4', '00000000', '00000000',
            'be04d373', '3ed48a9b', '00000000', '00000000',
            '00000000', '00000000', '40c1e6e3', '40764ece',
            '00000000', '00000000', '3e822f72', 'beb4a7bd',
            'bdecdafd', '3e0ee8ef',
        ],
    ],
    spin_analysis_refined => [
        [
            'bfa89d75886c4fa2', '3fcd22b524ae8bef', '0000000000000000', '0000000000000000',
            '3fc5c99f8aeb5be4', '3fedf53b5f039e5a', '3fc39dbf48e1ca6b', 'bfc66784314b30b4',
        ],
        [
            '3fa5f95fe0b5405c', 'bfc6f9787df0850b', '0000000000000000', '0000000000000000',
            'bfc059c27e41eb39', '3fda29d739e9dbf0', '0000000000000000', '0000000000000000',
            '0000000000000000', '0000000000000000', '40181080fcccfaa9', '400e918141200dfa',
            '0000000000000000', '0000000000000000', '3fd0068b6eda8302', 'bfd63d02220d153f',
            'bfbe2abd9fb0db38', '3fc22df5121af643',
        ],
    ],
    spin_analysis_refined_f32 => [
        [
            'bd44ebae', '3e6915a9', '00000000', '00000000',
            '3e2e4cff', '3f6fa9da', '3e1cedfa', 'be333c22',
        ],
        [
            '3d2fcafc', 'be37cbc4', '00000000', '00000000',
            'be02ce17', '3ed14eba', '00000000', '00000000',
            '00000000', '00000000', '40c08408', '40748c0b',
            '00000000', '00000000', '3e80345a', 'beb1e810',
            'bdf155f2', '3e116faa',
        ],
    ],
    spin_analysis_u => [
        [
            'bfa7f3263f8bfa79', '3fcc591ef3420b9d', '0000000000000000', '0000000000000000',
            '3fc711b7fc80bba6', '3fefb85cfb310204', '3fc3160639130a21', 'bfc5cc809eaa05db',
            '3f84d9d2680b0cc2', '3f84d9d2680b0cc2', '0000000000000000', '0000000000000000',
            '0000000000000000', '0000000000000000', '3f86a359784682e2', '3f86a359784682e2',
            '0000000000000000', '3f84d9d2680b0cc3', '3f84d9d2680b0cc3', '0000000000000000',
        ],
        [
            '3fa5a2b9a210099f', 'bfc68f9ea5a033bd', '0000000000000000', '0000000000000000',
            'bfc09a6e7f240172', '3fda91534dec885d', '0000000000000000', '0000000000000000',
            '0000000000000000', '0000000000000000', '40183cdc725b97d9', '400ec9d9c1b29e4b',
            '0000000000000000', '0000000000000000', '3fd045ee4b659fe1', 'bfd694f7c802b8c7',
            'bfbd9b5fbec85005', '3fc1dd1dea3020e3', '3f90d8a2e5ea7555', '3f90ad3b38cc2127',
            '3ee8f5920d0a92a3', '0000000000000000', '0000000000000000', '0000000000000000',
            '3fa626500916a9c8', '3fa6237d07687811', '3f0105fdc2b73552', '0000000000000000',
            '0000000000000000', '0000000000000000', '0000000000000000', '0000000000000000',
            '0000000000000000', '3fb4ab19604d8c93', '3fb5608c3e0127ab', '0000000000000000',
            '0000000000000000', '0000000000000000', '0000000000000000', '3fc12820c8e6b0ac',
            '3fc1276c087b243f', 'bf0105fdc2b734b9', '3fc7dd3f7947d00e', '3fc7a2c29ad17ef4',
            'bee8f5920d0a90ff',
        ],
    ],
    spin_analysis_u_f32 => [
        [
            'bd3f9933', '3e62c8f7', '00000000', '00000000',
            '3e388dc1', '3f7dc2e8', '3e18b031', 'be2e6405',
            '3c26ce93', '3c26ce93', '00000000', '00000000',
            '00000000', '00000000', '3c351acd', '3c351acd',
            '00000000', '3c26ce93', '3c26ce93', '00000000',
        ],
        [
            '3d2d15cf', 'be347cf4', '00000000', '00000000',
            'be04d373', '3ed48a9b', '00000000', '00000000',
            '00000000', '00000000', '40c1e6e3', '40764ece',
            '00000000', '00000000', '3e822f72', 'beb4a7bd',
            'bdecdafd', '3e0ee8ef', '3c86c517', '3c8569da',
            '3747ac2b', '00000000', '00000000', '00000000',
            '3d313280', '3d311be9', '38082fb6', '00000000',
            '00000000', '00000000', '00000000', '00000000',
            '00000000', '3da558cb', '3dab0462', '00000000',
            '00000000', '00000000', '00000000', '3e094106',
            '3e093b60', 'b8082f58', '3e3ee9fc', '3e3d1615',
            'b747ac77',
        ],
    ],
    spin_coefficient_index => [
        [
            '0',
        ],
        [
            '13',
        ],
    ],
    spin_coefficient_index_f32 => [
        [
            '0',
        ],
        [
            '13',
        ],
    ],
    spin_column => [
        [
            '3fd20dd750429b6d',
        ],
        [
            'bfc3a899ff7568b8',
        ],
    ],
    spin_column_f32 => [
        [
            '3e906ebb',
        ],
        [
            'be1d44d1',
        ],
    ],
    spin_scratch_len => [
        [
            '8',
        ],
        [
            '13',
        ],
    ],
    spin_scratch_len_f32 => [
        [
            '8',
        ],
        [
            '13',
        ],
    ],
    spin_synthesis => [
        [
            '3fb3fb8c7a058815', 'bfb7a0768696bf50', 'bfc4f70840848b2e', 'bfb3345906f121b6',
            'bfc72d17005759fa', '3fc267e3a4f5aaa1', '3faf1eddf4bfd4f5', '3fc031d4e522dbd2',
            '3fab299af381fc64', 'bf612b27cd135f30', 'bfa09dc381c54078', 'bfa3d5daf838e254',
            'bfc87adcbb76f582', '3fb239cf3cff1164', 'bfbb120a3c4a4c97', '3fbb9b637ab2e794',
            '3fa646a2f57499c2', 'bf87ea119739a968', 'bfaecabf064ec976', '3fb31f514b54ded8',
            'bfc2c0f980b1bc60', '3fb02c92f63bcb1d', 'bfa5f28407038e4a', 'bf97c002200123a4',
        ],
        [
            '3f97be118560c239', '3fc8836aecb30a79', 'bfa4626fe6750e2c', 'bfcde1b6a97c7c00',
            'bf88021abe8e0238', '3fd36f3c018a2f86', '3fab269b3943e7f4', 'bfc99a7fe6a1990d',
            'bfacce09da4b1224', '3fb641b01abde60f', '3fc2a24480111f5c', '3fadaae4d7f41790',
            '3fbd0eccfa7bcd4f', 'bfc30b5f69f71a24', 'bfc2e7d98c84e5aa', 'bfa86b91a450dd4a',
            'bfc305db23e7dfaa', '3fd26e37e01fb487', '3fc00a47fc3cf9e7', '3fd3047d1601d1d0',
            '3fc6aeba6aade524', 'bf87a00220c5eea0', 'bfa31fbe89602fe9', 'bfb7c1cd6ea31e50',
            'bf9ea9fd2d98fc1c', '3f73d6ff92b6cdc0', '3fa52b10ae23577d', '3faa01d43a9d25e2',
            '3fc2f7688a4b1735', 'bfb4b9e145cd3e75', '3fb1c2d25521758a', 'bfb34ae2d9f87936',
            'bfb1d0d0f9dd0946', '3fcc88189c5c629b', 'bf9d6ec290573326', '3fd9adc1c144fb68',
            '3fb6b5568ee3ff0e', '3fc9292d3fb924a3', '3fac585aac33214c', 'bfa10de7b9c194f8',
            'bf743c42e8152df0', '3fa3ebb1c3bf0708', '3fac0ed84b4d569e', 'bfae1f5de562f43f',
            '3fc585cec94e8215', 'bfc0769d8ff31bed', '3fc23ed6b745f031', '3fbf6bed8d119c76',
            'bf7cb7a750b13498', '3fdaff8f550fe0f7', 'bfb116aac9331164', '3fd5d5d565ee7cdc',
            'bf5b9b2944b70f40', '3fabb805458329e9', '3f987e0dfbf91e0e', 'bf9342d9e47ec510',
            '3fa40ae0e99f0474', '3fa42acfb28c9afc', 'bfa97b5045434851', '3f5c6a282cbc7060',
            '3fb1b54ce8c2ba95', 'bfc7aa740b9c0083', '3fd25873f186f468', 'bfabd1d6b6d943b6',
            '3fc94f5b9755559e', '3fd6d1fd533f27de', 'bfbb183c1ec137c6', '3fdcd192206be3b6',
            'bfc5984e97030172', '3fc0eed2ae3f287c', '3f79cebd97def720', 'bfabd1d6b6d943b3',
            'bf9cce677db16778', '3fbf1a1574fb1df2', 'bfc2095e49abb42e', 'bfbeb485f70944da',
            '3fc7a92ba9d912ec', 'bfd1119112ff78f9', '3fda1ae1383adbc9', '3fc0d9c6f967380a',
            '3faf4d91827f9de4', '3fdf71990f4295ee', 'bfd3517a2e19a762', '3fce5b015220ed3a',
            'bfc0e5ffcd51a5dc', 'bfc0d5327168e5e0', '3fbee6a705b4e5fa', 'bfa18a7439a27f42',
            'bfcbaec714d47e43', '3fc131628e36d015', '3fd6306f1f6ccfff', 'bfcabe8e80fe19d7',
            'bfce0f3ad66a8a90', '3fd7184030c84cb8', '3fc085cf05dc576c', 'bfccbda80f1ffb36',
        ],
    ],
    spin_synthesis_f32 => [
        [
            '3d9fdc63', 'bdbd03b4', 'be27b842', 'bd99a2c8',
            'be3968b8', '3e133f1d', '3d78f6ee', '3e018ea7',
            '3d594cd8', 'bb095940', 'bd04ee1c', 'bd1eaed8',
            'be43d6e6', '3d91ce7a', 'bdd89052', '3ddcdb1c',
            '3d323517', 'bc3f508e', 'bd7655f9', '3d98fa8a',
            'be1607cc', '3d816498', 'bd2f9421', 'bcbe0010',
        ],
        [
            '3cbdf08c', '3e441b58', 'bd23137f', 'be6f0db6',
            'bc4010d6', '3e9b79e0', '3d5934da', 'be4cd400',
            'bd667050', '3db20d81', '3e151224', '3d6d5727',
            '3de87668', 'be185afc', 'be173ecc', 'bd435c8e',
            'be182ed9', '3e9371bf', '3e005240', '3e9823e9',
            '3e3575d3', 'bc3d0013', 'bd18fdf5', 'bdbe0e6c',
            'bcf54fea', '3b9eb7f8', '3d295886', '3d500ea1',
            '3e17bb45', 'bda5cf0a', '3d8e1693', 'bd9a5717',
            'bd8e8687', '3e6440c5', 'bceb7614', '3ecd6e0e',
            '3db5aab4', '3e49496a', '3d62c2d5', 'bd086f3e',
            'bba1e229', '3d1f5d8c', '3d6076c2', 'bd70faf3',
            '3e2c2e77', 'be03b4ed', '3e11f6b6', '3dfb5f6c',
            'bbe5bd2f', '3ed7fc7b', 'bd88b556', '3eaeaeab',
            'badcd96d', '3d5dc02b', '3cc3f06c', 'bc9a16d0',
            '3d205707', '3d21567c', 'bd4bda82', '3ae35115',
            '3d8daa68', 'be3d53a1', '3e92c3a0', 'bd5e8eb6',
            '3e4a7add', '3eb68feb', 'bdd8c1e1', '3ee68c91',
            'be2cc275', '3e077696', '3bce75e4', 'bd5e8eb6',
            'bce6733f', '3df8d0ac', 'be104af3', 'bdf5a430',
            '3e3d495d', 'be888c89', '3ed0d70a', '3e06ce38',
            '3d7a6c8e', '3efb8cc9', 'be9a8bd1', '3e72d80b',
            'be072ffe', 'be06a993', '3df73538', 'bd0c53a1',
            'be5d7639', '3e098b15', '3eb18379', 'be55f475',
            'be7079d7', '3eb8c202', '3e042e79', 'be65ed41',
        ],
    ],
    spin_synthesis_u => [
        [
            '3fb3fb8c7a058815', 'bfb7a0768696bf50', 'bfc4f70840848b2e', 'bfb3345906f121b6',
            'bfc72d17005759fa', '3fc267e3a4f5aaa1', '3faf1eddf4bfd4f5', '3fc031d4e522dbd2',
            '3fab299af381fc64', 'bf612b27cd135f30', 'bfa09dc381c54078', 'bfa3d5daf838e254',
            'bfc87adcbb76f582', '3fb239cf3cff1164', 'bfbb120a3c4a4c97', '3fbb9b637ab2e794',
            '3fa646a2f57499c2', 'bf87ea119739a968', 'bfaecabf064ec976', '3fb31f514b54ded8',
            'bfc2c0f980b1bc60', '3fb02c92f63bcb1d', 'bfa5f28407038e4a', 'bf97c002200123a4',
            '3f638e94e446d4f9', '3f638e94e446d4f9', '0000000000000000', '3f638e94e446d4f9',
            '3f638e94e446d4f9', '0000000000000000', '3f638e94e446d4f9', '3f638e94e446d4f9',
            '0000000000000000', '3f638e94e446d4f9', '3f638e94e446d4f9', '0000000000000000',
            '3f638e94e446d4f9', '3f638e94e446d4f9', '0000000000000000', '3f638e94e446d4f9',
            '3f638e94e446d4f9', '0000000000000000', '3f638e94e446d4f9', '3f638e94e446d4f9',
            '0000000000000000', '3f638e94e446d4f9', '3f638e94e446d4f9', '0000000000000000',
            '3f638e94e446d4f9', '3f638e94e446d4f9', '0000000000000000', '3f638e94e446d4f9',
            '3f638e94e446d4f9', '0000000000000000', '3f638e94e446d4f9', '3f638e94e446d4f9',
            '0000000000000000', '3f638e94e446d4f9', '3f638e94e446d4f9', '0000000000000000',
        ],
        [
            '3f97be118560c239', '3fc8836aecb30a79', 'bfa4626fe6750e2c', 'bfcde1b6a97c7c00',
            'bf88021abe8e0238', '3fd36f3c018a2f86', '3fab269b3943e7f4', 'bfc99a7fe6a1990d',
            'bfacce09da4b1224', '3fb641b01abde60f', '3fc2a24480111f5c', '3fadaae4d7f41790',
            '3fbd0eccfa7bcd4f', 'bfc30b5f69f71a24', 'bfc2e7d98c84e5aa', 'bfa86b91a450dd4a',
            'bfc305db23e7dfaa', '3fd26e37e01fb487', '3fc00a47fc3cf9e7', '3fd3047d1601d1d0',
            '3fc6aeba6aade524', 'bf87a00220c5eea0', 'bfa31fbe89602fe9', 'bfb7c1cd6ea31e50',
            'bf9ea9fd2d98fc1c', '3f73d6ff92b6cdc0', '3fa52b10ae23577d', '3faa01d43a9d25e2',
            '3fc2f7688a4b1735', 'bfb4b9e145cd3e75', '3fb1c2d25521758a', 'bfb34ae2d9f87936',
            'bfb1d0d0f9dd0946', '3fcc88189c5c629b', 'bf9d6ec290573326', '3fd9adc1c144fb68',
            '3fb6b5568ee3ff0e', '3fc9292d3fb924a3', '3fac585aac33214c', 'bfa10de7b9c194f8',
            'bf743c42e8152df0', '3fa3ebb1c3bf0708', '3fac0ed84b4d569e', 'bfae1f5de562f43f',
            '3fc585cec94e8215', 'bfc0769d8ff31bed', '3fc23ed6b745f031', '3fbf6bed8d119c76',
            'bf7cb7a750b13498', '3fdaff8f550fe0f7', 'bfb116aac9331164', '3fd5d5d565ee7cdc',
            'bf5b9b2944b70f40', '3fabb805458329e9', '3f987e0dfbf91e0e', 'bf9342d9e47ec510',
            '3fa40ae0e99f0474', '3fa42acfb28c9afc', 'bfa97b5045434851', '3f5c6a282cbc7060',
            '3fb1b54ce8c2ba95', 'bfc7aa740b9c0083', '3fd25873f186f468', 'bfabd1d6b6d943b6',
            '3fc94f5b9755559e', '3fd6d1fd533f27de', 'bfbb183c1ec137c6', '3fdcd192206be3b6',
            'bfc5984e97030172', '3fc0eed2ae3f287c', '3f79cebd97def720', 'bfabd1d6b6d943b3',
            'bf9cce677db16778', '3fbf1a1574fb1df2', 'bfc2095e49abb42e', 'bfbeb485f70944da',
            '3fc7a92ba9d912ec', 'bfd1119112ff78f9', '3fda1ae1383adbc9', '3fc0d9c6f967380a',
            '3faf4d91827f9de4', '3fdf71990f4295ee', 'bfd3517a2e19a762', '3fce5b015220ed3a',
            'bfc0e5ffcd51a5dc', 'bfc0d5327168e5e0', '3fbee6a705b4e5fa', 'bfa18a7439a27f42',
            'bfcbaec714d47e43', '3fc131628e36d015', '3fd6306f1f6ccfff', 'bfcabe8e80fe19d7',
            'bfce0f3ad66a8a90', '3fd7184030c84cb8', '3fc085cf05dc576c', 'bfccbda80f1ffb36',
            '3f5debfec65b0910', '3f581114be9f8d24', '3f0cf52a833af949', '3f5debfec65b0911',
            '3f581114be9f8d24', 'bf0cf52a833af94b', '3f5debfec65b0910', '3f581114be9f8d24',
            '3f0cf52a833af949', '3f5debfec65b0910', '3f581114be9f8d24', 'bf0cf52a833af949',
            '3f69c77f84abd6ba', '3f6cc6e842672fcd', '3f2a270015aa961c', '3f6b9b844b455247',
            '3f6af2e37bcdb440', 'bee570ef4e02d2b6', '3f6b9b844b455246', '3f6af2e37bcdb440',
            '3ee570ef4e02d27c', '3f69c77f84abd6ba', '3f6cc6e842672fcd', 'bf2a270015aa961b',
            '3f69c77f84abd6ba', '3f6cc6e842672fcd', '3f2a270015aa961d', '3f6b9b844b455246',
            '3f6af2e37bcdb440', 'bee570ef4e02d2e4', '3f6b9b844b455247', '3f6af2e37bcdb440',
            '3ee570ef4e02d2c0', '3f69c77f84abd6ba', '3f6cc6e842672fcd', 'bf2a270015aa961b',
            '3f779541ec65883e', '3f7b5f2767f29f39', '0000000000000000', '3f78f2ff42d275e2',
            '3f7a016a1185b194', '3f130ed7776b9536', '3f796f21a9825c24', '3f798547aad5cb53',
            'bbee25f96d678316', '3f78f2ff42d275e2', '3f7a016a1185b195', 'bf130ed7776b953a',
            '3f779541ec65883e', '3f7b5f2767f29f39', '3bf055b4aca70c38', '3f78f2ff42d275e2',
            '3f7a016a1185b194', '3f130ed7776b9535', '3f796f21a9825c24', '3f798547aad5cb53',
            'bbe3a323382f3870', '3f78f2ff42d275e2', '3f7a016a1185b194', 'bf130ed7776b9538',
            '3f82904f30f431dc', '3f8458b3b538bb34', 'bf1cde6d614378fa', '3f83663218908016',
            '3f8382d0cd9c6cf9', 'bf000425a8563ca6', '3f83663218908016', '3f8382d0cd9c6cfa',
            '3f000425a8563c9a', '3f82904f30f431dc', '3f8458b3b538bb34', '3f1cde6d614378fc',
            '3f82904f30f431dc', '3f8458b3b538bb34', 'bf1cde6d614378f8', '3f83663218908016',
            '3f8382d0cd9c6cf9', 'bf000425a8563cc0', '3f83663218908016', '3f8382d0cd9c6cfa',
            '3f000425a8563cae', '3f82904f30f431dc', '3f8458b3b538bb34', '3f1cde6d61437908',
            '3f88d4598e61fcc6', '3f8bb08960e9a8e8', '0000000000000000', '3f8a3ca609294c13',
            '3f8a483ce622599a', 'bf31a4399d3f4339', '3f8a3ce7f750f70b', '3f8a47faf7faaea3',
            'bbc5bb7c9e77d8c4', '3f8a3ca609294c13', '3f8a483ce622599a', '3f31a4399d3f4338',
            '3f88d4598e61fcc6', '3f8bb08960e9a8e8', '3bf8db771cfe3403', '3f8a3ca609294c13',
            '3f8a483ce622599b', 'bf31a4399d3f433a', '3f8a3ce7f750f70b', '3f8a47faf7faaea3',
            'bbf62d1ebefc62ba', '3f8a3ca609294c14', '3f8a483ce622599a', '3f31a4399d3f4338',
            '3f8feee1128c534e', '3f908dff8e5638a0', 'bf44503c9216d63c', '3f9068930f71fcef',
            '3f901cdd082a6558', '3f2ad94b42383101', '3f9068930f71fcf0', '3f901cdd082a6558',
            'bf2ad94b42383107', '3f8feee1128c534f', '3f908dff8e5638a0', '3f44503c9216d63c',
            '3f8feee1128c5350', '3f908dff8e5638a0', 'bf44503c9216d63b', '3f9068930f71fcef',
            '3f901cdd082a6558', '3f2ad94b423830f9', '3f9068930f71fcf0', '3f901cdd082a6558',
            'bf2ad94b42383102', '3f8feee1128c534f', '3f908dff8e5638a0', '3f44503c9216d63e',
            '3f92fef2fdbd9af2', '3f9187be501ffa88', 'bf1dceda17b4378b', '3f92fef2fdbd9af2',
            '3f9187be501ffa88', '3f1dceda17b43770', '3f92fef2fdbd9af2', '3f9187be501ffa88',
            'bf1dceda17b4378d', '3f92fef2fdbd9af2', '3f9187be501ffa88', '3f1dceda17b43770',
        ],
    ],
    spin_synthesis_u_f32 => [
        [
            '3d9fdc63', 'bdbd03b4', 'be27b842', 'bd99a2c8',
            'be3968b8', '3e133f1d', '3d78f6ee', '3e018ea7',
            '3d594cd8', 'bb095940', 'bd04ee1c', 'bd1eaed8',
            'be43d6e6', '3d91ce7a', 'bdd89052', '3ddcdb1c',
            '3d323517', 'bc3f508e', 'bd7655f9', '3d98fa8a',
            'be1607cc', '3d816498', 'bd2f9421', 'bcbe0010',
            '3b1c74a7', '3b1c74a7', '00000000', '3b1c74a7',
            '3b1c74a7', '00000000', '3b1c74a7', '3b1c74a7',
            '00000000', '3b1c74a7', '3b1c74a7', '00000000',
            '3b1c74a8', '3b1c74a8', '00000000', '3b1c74a8',
            '3b1c74a8', '00000000', '3b1c74a8', '3b1c74a8',
            '00000000', '3b1c74a8', '3b1c74a8', '00000000',
            '3b1c74a7', '3b1c74a7', '00000000', '3b1c74a7',
            '3b1c74a7', '00000000', '3b1c74a7', '3b1c74a7',
            '00000000', '3b1c74a7', '3b1c74a7', '00000000',
        ],
        [
            '3cbdf08c', '3e441b58', 'bd23137f', 'be6f0db6',
            'bc4010d6', '3e9b79e0', '3d5934da', 'be4cd400',
            'bd667050', '3db20d81', '3e151224', '3d6d5727',
            '3de87668', 'be185afc', 'be173ecc', 'bd435c8e',
            'be182ed9', '3e9371bf', '3e005240', '3e9823e9',
            '3e3575d3', 'bc3d0013', 'bd18fdf5', 'bdbe0e6c',
            'bcf54fea', '3b9eb7f8', '3d295886', '3d500ea1',
            '3e17bb45', 'bda5cf0a', '3d8e1693', 'bd9a5717',
            'bd8e8687', '3e6440c5', 'bceb7614', '3ecd6e0e',
            '3db5aab4', '3e49496a', '3d62c2d5', 'bd086f3e',
            'bba1e229', '3d1f5d8c', '3d6076c2', 'bd70faf3',
            '3e2c2e77', 'be03b4ed', '3e11f6b6', '3dfb5f6c',
            'bbe5bd2f', '3ed7fc7b', 'bd88b556', '3eaeaeab',
            'badcd96d', '3d5dc02b', '3cc3f06c', 'bc9a16d0',
            '3d205707', '3d21567c', 'bd4bda82', '3ae35115',
            '3d8daa68', 'be3d53a1', '3e92c3a0', 'bd5e8eb6',
            '3e4a7add', '3eb68feb', 'bdd8c1e1', '3ee68c91',
            'be2cc275', '3e077696', '3bce75e4', 'bd5e8eb6',
            'bce6733f', '3df8d0ac', 'be104af3', 'bdf5a430',
            '3e3d495d', 'be888c89', '3ed0d70a', '3e06ce38',
            '3d7a6c8e', '3efb8cc9', 'be9a8bd1', '3e72d80b',
            'be072ffe', 'be06a993', '3df73538', 'bd0c53a1',
            'be5d7639', '3e098b15', '3eb18379', 'be55f475',
            'be7079d7', '3eb8c202', '3e042e79', 'be65ed41',
            '3aef5ff6', '3ac088a6', '3867a951', '3aef5ff6',
            '3ac088a6', 'b867a951', '3aef5ff6', '3ac088a6',
            '3867a951', '3aef5ff6', '3ac088a6', 'b867a951',
            '3b4e3bfd', '3b663742', '395137fe', '3b5cdc23',
            '3b57971c', 'b72b8777', '3b5cdc23', '3b57971c',
            '372b8777', '3b4e3bfd', '3b663742', 'b95137fe',
            '3b4e3bfd', '3b663742', '395137fe', '3b5cdc23',
            '3b57971c', 'b72b8777', '3b5cdc23', '3b57971c',
            '372b8777', '3b4e3bfd', '3b663742', 'b95137fe',
            '3bbcaa11', '3bdaf93c', '00000000', '3bc797fb',
            '3bd00b51', '389876b0', '3bcb790f', '3bcc2a3e',
            '9f712fca', '3bc797fb', '3bd00b51', 'b89876b0',
            '3bbcaa11', '3bdaf93c', '1f82ada6', '3bc797fb',
            '3bd00b51', '389876b0', '3bcb790f', '3bcc2a3e',
            '9f1d191f', '3bc797fb', '3bd00b51', 'b89876b0',
            '3c14827a', '3c22c59d', 'b8e6f36b', '3c1b3191',
            '3c1c1686', 'b8002129', '3c1b3191', '3c1c1686',
            '38002129', '3c14827a', '3c22c59d', '38e6f36b',
            '3c14827a', '3c22c59d', 'b8e6f36b', '3c1b3191',
            '3c1c1686', 'b8002129', '3c1b3191', '3c1c1686',
            '38002129', '3c14827a', '3c22c59d', '38e6f36b',
            '3c46a2cd', '3c5d844c', '00000000', '3c51e531',
            '3c5241e7', 'b98d21d4', '3c51e740', '3c523fd8',
            '9e2ddbea', '3c51e531', '3c5241e7', '398d21d4',
            '3c46a2cd', '3c5d844c', '1fc6dbc1', '3c51e531',
            '3c5241e7', 'b98d21d5', '3c51e740', '3c523fd8',
            '9fb168ff', '3c51e531', '3c5241e7', '398d21d4',
            '3c7f7708', '3c846ffc', 'ba2281e6', '3c834498',
            '3c80e6e8', '3956ca42', '3c834498', '3c80e6e8',
            'b956ca42', '3c7f7708', '3c846ffc', '3a2281e6',
            '3c7f7708', '3c846ffc', 'ba2281e6', '3c834498',
            '3c80e6e8', '3956ca42', '3c834498', '3c80e6e8',
            'b956ca42', '3c7f7708', '3c846ffc', '3a2281e6',
            '3c97f798', '3c8c3df2', 'b8ee76da', '3c97f798',
            '3c8c3df2', '38ee76da', '3c97f798', '3c8c3df2',
            'b8ee76da', '3c97f798', '3c8c3df2', '38ee76da',
        ],
    ],
    spin_value => [
        [
            'bf95f1c053f302bf',
        ],
        [
            '3fd00efd87590ee6',
        ],
    ],
    spin_value_f32 => [
        [
            'bcaf8dfa',
        ],
        [
            '3e8077ed',
        ],
    ],
    synthesis => [
        [
            '3fd20dd750429b6d', '3fc20dd750429b6e', '3fe20dd750429b6c', '3fe6914d24534248',
            '3c90000000000000', 'bfc20dd750429b6a', '3fd20dd750429b6d', '3fdb14c2f863e923',
        ],
        [
            'bfb3878edc470e26', '3fd717db5a43f767', '3fe05b78e6873d4f', '3fd264d23431b924',
            '3fd4f378ecdaa17b', 'bfa4ad0e4985d016', '3fd57b50540ab0d4', '3fe0a0dc91335c30',
            '3fe1de94caf9cf7f', '3ff38492ec69cfda', 'bfd0fe5093cc6818', 'bfdff0f2cd1bfefc',
            'bfd6a95af91a0924', '3fb6eb4e73818f3a', '3fe1835f579253f5',
        ],
    ],
    synthesis_at => [
        [
            '3fb344271d32fb04',
        ],
        [
            '3fe3405393a10a4c',
        ],
    ],
    synthesis_at_f32 => [
        [
            '3d9a213c',
        ],
        [
            '3f1a029c',
        ],
    ],
    synthesis_f32 => [
        [
            '3e906eba', '3e106eba', '3f106ebb', '3f348a6a',
            '32800000', 'be106eba', '3e906ebc', '3ed8a619',
        ],
        [
            'bd9c3c74', '3eb8bed8', '3f02dbc4', '3e932692',
            '3ea79bc5', 'bd256856', '3eabda83', '3f0506e2',
            '3f0ef4a6', '3f9c2496', 'be87f282', 'beff8794',
            'beb54ad8', '3db75a6c', '3f0c1af9',
        ],
    ],
    synthesis_u => [
        [
            '3fd20dd750429b6d', '3fc20dd750429b6e', '3fe20dd750429b6c', '3fe6914d24534248',
            '3c90000000000000', 'bfc20dd750429b6a', '3fd20dd750429b6d', '3fdb14c2f863e923',
            '3fb1b075fe967668', '3fb1b075fe967668', '3fb1b075fe967668', '3fb1b075fe967668',
            '3fb1b075fe967668', '3fb1b075fe967668', '3fb1b075fe967668', '3fb1b075fe967668',
        ],
        [
            'bfb3878edc470e26', '3fd717db5a43f767', '3fe05b78e6873d4f', '3fd264d23431b924',
            '3fd4f378ecdaa17b', 'bfa4ad0e4985d016', '3fd57b50540ab0d4', '3fe0a0dc91335c30',
            '3fe1de94caf9cf7f', '3ff38492ec69cfda', 'bfd0fe5093cc6818', 'bfdff0f2cd1bfefc',
            'bfd6a95af91a0924', '3fb6eb4e73818f3a', '3fe1835f579253f5', '3fbfeead44fe3aed',
            '3fc0e9932f8615d1', '3fc072c7fd211b3a', '3fc072c7fd211b3a', '3fc0e9932f8615d1',
            '3fc2327096a5b3db', '3fc2eaee0e405391', '3fc3194f6cc5ec0b', '3fc3194f6cc5ec0b',
            '3fc2eaee0e405391', '3fbfeead44fe3aed', '3fc0e9932f8615d1', '3fc072c7fd211b3a',
            '3fc072c7fd211b3a', '3fc0e9932f8615d1',
        ],
    ],
    synthesis_u_f32 => [
        [
            '3e906eba', '3e106eba', '3f106ebb', '3f348a6a',
            '32800000', 'be106eba', '3e906ebc', '3ed8a619',
            '3d8d83b0', '3d8d83b0', '3d8d83b0', '3d8d83b0',
            '3d8d83b0', '3d8d83b0', '3d8d83b0', '3d8d83b0',
        ],
        [
            'bd9c3c74', '3eb8bed8', '3f02dbc4', '3e932692',
            '3ea79bc5', 'bd256856', '3eabda83', '3f0506e2',
            '3f0ef4a6', '3f9c2496', 'be87f282', 'beff8794',
            'beb54ad8', '3db75a6c', '3f0c1af9', '3dff756a',
            '3e074c99', '3e03963f', '3e03963f', '3e074c9a',
            '3e119385', '3e17576f', '3e18ca7b', '3e18ca7a',
            '3e175771', '3dff756a', '3e074c99', '3e03963f',
            '3e03963f', '3e074c9a',
        ],
    ],
);

my %SIZE = map { $_ => 1 } qw(spin_scratch_len equal_area_pixels spin_coefficient_index coefficient_index);
my %REAL = map { $_ => 1 } qw(spin_value synthesis_at);

sub series { my ( $n, $f ) = @_; return [ map { $f->($_) } 0 .. $n - 1 ] }
sub zeros  { my ($n) = @_; return [ (0) x $n ] }
sub spin_coef  { return series( 2 * $_[0], sub { $_[0] % 2 ? 0.05 * int( $_[0] / 2 ) : 0.1 * int( $_[0] / 2 ) - 0.4 } ) }
sub spin_input { return series( 2 * $_[0], sub { $_[0] % 2 ? 0.05 * int( $_[0] / 2 ) : 0.1 * int( $_[0] / 2 ) - 0.5 } ) }
sub sd_list    { return series( $_[0], sub { 0.05 + 0.01 * $_[0] } ) }
sub real_map   { return series( $_[0], sub { 0.25 * $_[0] - 1.0 } ) }

my @COEF3 = ( 1.0, 0.0, 0.5, 0.0, 0.25, -0.5 );
my @COEF6 = ( 1.0, 0.0, 0.5, 0.0, -0.75, 0.0, 0.25, -0.5, 0.125, 0.375, -0.5, 0.25 );

# Each case: a sub that gives [ arguments, indexes of the output arguments ] with fresh arrays.
# Spin cases: spin 1, top 1, n_side 1 (4 coefficients, 12 pixels, scratch 8) and
# spin 2, top 2, n_side 2 (9 coefficients, 48 pixels, scratch 13).
# Transform cases: top 1 on 2 Gauss-Legendre rings of 4 samples (scratch 84) and
# top 2 on 3 rings of 5 samples (scratch 146).
my @SPIN = ( [ 1, 1, 1, 4, 12, 8 ], [ 2, 2, 2, 9, 48, 13 ] );
my @TRAN = ( [ 1, 2, 4, 3, 8, 84 ], [ 2, 3, 5, 6, 15, 146 ] );

sub spin_case {
    my ( $name, $i ) = @_;
    my ( $s, $top, $n, $nc, $np, $sl ) = @{ $SPIN[$i] };
    my $sd_in = $i ? sd_list( 2 * $nc ) : [0.1];
    my $sd_map = $i ? sd_list( 2 * $np ) : [0.1];
    my %make = (
        spin_synthesis => sub { [ [ $s, spin_coef($nc), $top, $n, zeros( 2 * $np ), zeros($sl) ], [4] ] },
        spin_analysis  => sub { [ [ $s, spin_input($np), $n, $top, zeros( 2 * $nc ), zeros($sl) ], [4] ] },
        spin_analysis_refined => sub {
            my %buf = ( residual => zeros( 2 * $np ), delta => zeros( 2 * $nc ), scratch => zeros($sl) );
            [ [ $s, spin_input($np), $n, $top, $i + 1, zeros( 2 * $nc ), \%buf ], [5] ];
        },
        spin_synthesis_u => sub {
            [ [ $s, spin_coef($nc), $sd_in, $top, $n, zeros( 2 * $np ), zeros( 3 * $np ), zeros($sl) ], [ 5, 6 ] ];
        },
        spin_analysis_u => sub {
            [ [ $s, spin_input($np), $sd_map, $n, $top, zeros( 2 * $nc ), zeros( 3 * $nc ), zeros($sl) ], [ 5, 6 ] ];
        },
    );
    return $make{$name}->();
}

sub tran_case {
    my ( $name, $i ) = @_;
    my ( $top, $nr, $lon, $nc, $np, $sl ) = @{ $TRAN[$i] };
    my $coef = [ $i ? @COEF6 : @COEF3 ];
    my $grid = [ 0, $nr, $lon ];
    my %make = (
        synthesis_at => sub { [ [ $coef, $top, 0.4 + $i, 0.3 ], [] ] },
        synthesis    => sub { [ [ $coef, $top, $grid, zeros($np), zeros($sl) ], [3] ] },
        analysis     => sub { [ [ real_map($np), $grid, $top, zeros( 2 * $nc ), zeros($sl) ], [3] ] },
        synthesis_u  => sub {
            my $sd = $i ? sd_list( 2 * $nc ) : [0.1];
            [ [ $coef, $sd, $top, $grid, zeros($np), zeros($np), zeros($sl) ], [ 4, 5 ] ];
        },
        analysis_u => sub {
            my $sd = $i ? sd_list($np) : [0.1];
            [ [ real_map($np), $sd, $grid, $top, zeros( 2 * $nc ), zeros( 3 * $nc ), zeros($sl) ], [ 4, 5 ] ];
        },
    );
    return $make{$name}->();
}

my %CASE = (
    spin_column => [
        sub { [ [ 0, 0, 0.7, [0] ], [3] ] },
        sub { [ [ 2, 1, 1.1, [0] ], [3] ] },
    ],
    spin_value => [
        sub { [ [ 0,  0, 3, 0.7 ], [] ] },
        sub { [ [ 2, -1, 4, 1.1 ], [] ] },
    ],
    equal_area_rings => [
        sub { [ [ 1, zeros(9) ],  [1] ] },
        sub { [ [ 2, zeros(21) ], [1] ] },
    ],
    spin_scratch_len       => [ sub { [ [1], [] ] },       sub { [ [2], [] ] } ],
    equal_area_pixels      => [ sub { [ [1], [] ] },       sub { [ [2], [] ] } ],
    spin_coefficient_index => [ sub { [ [ 1, 1, -1 ], [] ] }, sub { [ [ 3, 2, 2 ], [] ] } ],
    coefficient_index      => [ sub { [ [ 2, 2, 1 ], [] ] },  sub { [ [ 3, 2, 0 ], [] ] } ],
    ring_weights => [
        sub { [ [ [ 1, 4 ], zeros(4), zeros(4) ], [ 1, 2 ] ] },
        sub { [ [ [ 2, 5 ], zeros(5), zeros(5) ], [ 1, 2 ] ] },
    ],
);
for my $name (qw(spin_synthesis spin_analysis spin_analysis_refined spin_synthesis_u spin_analysis_u)) {
    my $n = $name;
    $CASE{$n} = [ map { my $i = $_; sub { spin_case( $n, $i ) } } 0 .. 1 ];
}
for my $name (qw(synthesis_at synthesis analysis synthesis_u analysis_u)) {
    my $n = $name;
    $CASE{$n} = [ map { my $i = $_; sub { tran_case( $n, $i ) } } 0 .. 1 ];
}

sub bits {
    my ( $fmt, @value ) = @_;
    return unpack 'H*', pack "${fmt}>*", @value;
}

no strict 'refs';    ## no critic (ProhibitNoStrict) -- call each function by its name
for my $base ( sort keys %CASE ) {
    for my $suffix ( q{}, '_f32' ) {
        my $name = "$base$suffix";
        my $fmt  = $suffix ? 'f' : 'd';
        for my $i ( 0 .. 1 ) {
            my ( $args, $outs ) = @{ $CASE{$base}[$i]->() };
            my $got    = &{"Math::RiceMath::Sht::$name"}( @{$args} );
            my $expect = join q{}, @{ $EXPECT{$name}[$i] };
            if ( $SIZE{$base} ) {
                is( $got, $expect, "$name case $i has the Rust value" );
                next;
            }
            my @flat = $REAL{$base} ? ($got) : map { @{ $args->[$_] } } @{$outs};
            is( bits( $fmt, @flat ), $expect, "$name case $i has the Rust bits" );
        }
    }
}
use strict 'refs';

# One error case for each module; the fields are those of the C detail.
my @ERROR = (
    [   spin => sub { spin_value( 3, 0, 4, 0.5 ) },
        'Invalid', 1, 'spin', 'ERR_SPIN'
    ],
    [   rings => sub { ring_weights( [ 1, 4 ], [0], [ 0, 0, 0, 0 ] ) },
        'Length', 2, 'cosines', 'wrong buffer length'
    ],
    [   transform => sub { coefficient_index( 2, 3, 0 ) },
        'Invalid', 1, 'ERR_FIELD', 'ERR_TRANSFORM'
    ],
);
for my $case (@ERROR) {
    my ( $module, $code, $kind, $status, $field, $reason ) = @{$case};
    my $class = "Math::RiceMath::Sht::Error::$kind";
    my $err   = dies { $code->() };
    isa_ok( $err, [ $class, 'Math::RiceMath::Sht::Error' ], "$module error class" );
    is( $err->status,    $status, "$module status" );
    is( $err->kind,      $status, "$module kind of the detail" );
    is( $err->kind_name, $kind,   "$module kind name" );
    is( $err->field,     $field,  "$module field" );
    is( $err->reason,    $reason, "$module reason" );
    like( "$err", qr/\A\Q$kind\E:[ ]field[ ]\Q$field\E/x, "$module error stringifies to its message" );
}

# Wrong arguments die with a message.
like( dies { spin_analysis_refined( 0, [], 1, 1, 1, [], [] ) }, qr/buffers must be a hash/x, 'buffers must be a hash' );
like( dies { spin_value(1) }, qr/5 arguments expected|4 arguments expected/x, 'argument count is checked' );

# Every exported name of this part has POD.
open my $fh, '<', "${base}lib/Math/RiceMath/Sht.pm" or croak "Sht.pm: $!";
my $source = do { local $/ = undef; <$fh> };
close $fh;
for my $name (@Math::RiceMath::Sht::EXPORT_OK) {
    like( $source, qr/^=head2[ ]\Q$name\E\(/mx, "$name has POD" );
}
is( scalar @Math::RiceMath::Sht::EXPORT_OK, 54, 'twenty-seven functions and their _f32 twins are exported' );

done_testing;

1;
