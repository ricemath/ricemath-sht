package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Sht qw(
    legendre_column legendre_column_f32 legendre_value legendre_value_f32
    gauss_legendre_rings gauss_legendre_rings_f32 polar polar_f32
    wigner_d wigner_d_f32 rotate rotate_f32 rotate_u rotate_u_f32
    power_spectrum power_spectrum_f32 power_spectrum_u power_spectrum_u_f32
);

# Run from the repository root (prove perl/t) or from perl/ (prove t).
my $base = -e 'perl/MANIFEST' ? 'perl/' : q{};

# The expected bits come from one run of the Rust functions of the ricemath-sht crate
# (generic over f64 and f32) with the inputs below. A float is its IEEE bits in
# big-endian hexadecimal: 16 digits for f64, 8 digits for f32.
my %EXPECT = (
    gauss_legendre_rings => [
        [   '3fe8c97ef43f7248', '0000000000000000', 'bfe8c97ef43f7248', '3fe1c71c71c71c6f',
            '3fec71c71c71c71c', '3fe1c71c71c71c6f',
        ],
        [   '3feb8e6dbcf63985', '3fd5c23fd9dd3dfc', 'bfd5c23fd9dd3dfc', 'bfeb8e6dbcf63985',
            '3fd64340f7e7b66c', '3fe4de5f840c24cb', '3fe4de5f840c24cb', '3fd64340f7e7b66c',
        ],
    ],
    gauss_legendre_rings_f32 => [
        [ '3f464bf8', '00000000', 'bf464bf8', '3f0e38e4', '3f638e39', '3f0e38e4', ],
        [   '3f5c736e', '3eae11ff', 'beae11ff', 'bf5c736e',
            '3eb21a08', '3f26f2fc', '3f26f2fc', '3eb21a08',
        ],
    ],
    legendre_column => [
        [ '3fd20dd750429b6d', '3fbf454378577499', 'bfd0667e1592142d', 'bfd00becd154fa55', ],
        [ '3fd28a8992aef2d9', 'bfd887142a166e24', '3fc815eed582e4f0', ],
    ],
    legendre_column_f32 => [
        [ '3e906ebb', '3dfa2a1c', 'be8333f1', 'be805f67', ],
        [ '3e94544d', 'bec438a1', '3e40af77', ],
    ],
    legendre_value     => [ [ '3fd457905f90a346', ], [ '3fcac125732e0ddd', ], ],
    legendre_value_f32 => [ [ '3ea2bc83', ],         [ '3e56092c', ], ],
    polar              => [
        [ '4001e3779b97f4a8', '3fc24834df792128', '3ff1b6e192ebbe44', '3fa66f498b7b8ad0', ],
        [ '400854bfb363dc39', '3fd4d4e238a63bb3', '4007cfc1dc00636a', '3fc28a2383eaa8f3', ],
    ],
    polar_f32 => [
        [ '400f1bbd', '3e1241a7', '3f8db70d', '3d337a4c', ],
        [ '4042a5fe', '3ea6a711', '403e7e0f', '3e14511b', ],
    ],
    power_spectrum => [
        [ '3ff0000000000000', '3fd2aaaaaaaaaaab', ],
        [ '3ff0000000000000', '3fd2aaaaaaaaaaab', '3fd3333333333333', ],
    ],
    power_spectrum_f32 => [ [ '3f800000', '3e955555', ], [ '3f800000', '3e955555', '3e99999a', ], ],
    power_spectrum_u   => [
        [   '3ff0000000000000', '3fd2aaaaaaaaaaab', '3fc999999999999a', '3fb4e6fdf33cf031',
            '3f847ae147ae147c', '3f91111111111111',
        ],
        [   '3ff0000000000000', '3fd2aaaaaaaaaaab', '3fd3333333333333', '3fb999999999999a',
            '3fb74e9db34f60f0', '3fb5da06c43a7c9d', '3f647ae147ae147c', '3f93c36113404ea5',
            '3fa227d028a1dfba',
        ],
    ],
    power_spectrum_u_f32 => [
        [ '3f800000', '3e955555', '3e4ccccd', '3da737f0', '3c23d70b', '3c888889', ],
        [   '3f800000', '3e955555', '3e99999a', '3dcccccd', '3dba74ed', '3daed036',
            '3b23d70b', '3c9e1b08', '3d113e81',
        ],
    ],
    rotate => [
        [   '3ff0000000000000', '0000000000000000', '3fe646d48e81aa08', '0000000000000000',
            'bfb89b37340140c4', 'bfdb991f64c6ec97',
        ],
        [   '3ff0000000000000', '0000000000000000', 'bfc0ab9d31e1feb6', '0000000000000000',
            '3fed434849c48954', '0000000000000000', 'bfc7b0747049bd25', 'bfe41b1350922d5b',
            'bf9f664f1549ead4', '3fde6e1aae57ae6b', 'bfcf7f5100b2a4a8', 'bfcaf1fe37b5da2a',
        ],
    ],
    rotate_f32 => [
        [ '3f800000', '00000000', '3f3236a5', '00000000', 'bdc4d9bb', 'bedcc8fb', ],
        [   '3f800000', '00000000', 'be055ceb', '00000000', '3f6a1a42', '00000000',
            'be3d83a2', 'bf20d89b', 'bcfb3295', '3ef370d5', 'be7bfa89', 'be578ff5',
        ],
    ],
    rotate_u => [
        [   '3ff0000000000000', '0000000000000000', '3fe646d48e81aa08', '0000000000000000',
            'bfb89b37340140c4', 'bfdb991f64c6ec97', '3f847ae147ae147c', '0000000000000000',
            '0000000000000000', '3f8cfac2e6b6c5d9', '0000000000000000', '0000000000000000',
            '3f8099f39a91f409', '3f841bde2545dc42', '3f4332614c4d5026',
        ],
        [   '3ff0000000000000', '0000000000000000', 'bfc0ab9d31e1feb6', '0000000000000000',
            '3fed434849c48954', '0000000000000000', 'bfc7b0747049bd25', 'bfe41b1350922d5b',
            'bf9f664f1549ead4', '3fde6e1aae57ae6b', 'bfcf7f5100b2a4a8', 'bfcaf1fe37b5da2a',
            '3f647ae147ae147c', '0000000000000000', '0000000000000000', '3f98b25654b1eeca',
            '0000000000000000', '0000000000000000', '3fa5a08aae096b32', '0000000000000000',
            '0000000000000000', '3f746f890909281f', '3f886008608a6916', 'bf6861d4788f309e',
            '3f9054586084bffb', '3f94f68d2cb19537', 'bf69c0c450697718', '3f8f7a75f1e1008d',
            '3f901e6596f91dfb', 'bf68b0216e13b450',
        ],
    ],
    rotate_u_f32 => [
        [   '3f800000', '00000000', '3f3236a5', '00000000', 'bdc4d9bb', 'bedcc8fb',
            '3c23d70b', '00000000', '00000000', '3c67d618', '00000000', '00000000',
            '3c04cf9d', '3c20def1', '3a199309',
        ],
        [   '3f800000', '00000000', 'be055ceb', '00000000', '3f6a1a42', '00000000',
            'be3d83a2', 'bf20d89b', 'bcfb3295', '3ef370d5', 'be7bfa89', 'be578ff5',
            '3b23d70b', '00000000', '00000000', '3cc592b3', '00000000', '00000000',
            '3d2d0455', '00000000', '00000000', '3ba37c48', '3c430043', 'bb430ea6',
            '3c82a2c3', '3ca7b46a', 'bb4e0624', '3c7bd3af', '3c80f32d', 'bb45810c',
        ],
    ],
    wigner_d => [
        [   '3fec3ccb294fcec9', '3fdd276a378efe7b', '3fbe19a6b58189b6', 'bfdd276a378efe7b',
            '3fe87996529f9d93', '3fdd276a378efe7b', '3fbe19a6b58189b6', 'bfdd276a378efe7a',
            '3fec3ccb294fcec9',
        ],
        [   '3fe0e74df840c295', '3fe4ba2f9c81675f', '3fdf20cd9f44e02e', '3fcf2a56beafef65',
            '3fb31b8fa6e8906d', 'bfe4ba2f9c81675d', 'bfb144912093f3a4', '3fdfafbbbc60a625',
            '3fe0ac6e27762efc', '3fcf2a56beafef67', '3fdf20cd9f44e02e', 'bfdfafbbbc60a624',
            'bfc87f00e29a0853', '3fdfafbbbc60a624', '3fdf20cd9f44e02e', 'bfcf2a56beafef67',
            '3fe0ac6e27762efc', 'bfdfafbbbc60a626', 'bfb144912093f3a5', '3fe4ba2f9c81675d',
            '3fb31b8fa6e8906b', 'bfcf2a56beafef63', '3fdf20cd9f44e02b', 'bfe4ba2f9c81675f',
            '3fe0e74df840c297',
        ],
    ],
    wigner_d_f32 => [
        [   '3f61e659', '3ee93b52', '3df0cd35', 'bee93b52', '3f43ccb3', '3ee93b52',
            '3df0cd35', 'bee93b52', '3f61e659',
        ],
        [   '3f073a6f', '3f25d17d', '3ef9066e', '3e7952b6', '3d98dc7e', 'bf25d17d',
            'bd8a248d', '3efd7ddd', '3f056371', '3e7952b7', '3ef9066e', 'befd7ddd',
            'be43f80a', '3efd7ddd', '3ef9066e', 'be7952b7', '3f056371', 'befd7ddd',
            'bd8a248d', '3f25d17d', '3d98dc7d', 'be7952b6', '3ef9066d', 'bf25d17d',
            '3f073a70',
        ],
    ],
);

my @COEF1 = ( 1.0, 0.0, 0.5, 0.0,  0.25, -0.5 );
my @COEF2 = ( 1.0, 0.0, 0.5, 0.0, -0.75, 0.0, 0.25, -0.5, 0.125, 0.375, -0.5, 0.25 );
my @SD2   = map { 0.05 + 0.01 * $_ } 0 .. 11;

# Each case: [ arguments, indexes of the output arguments ]. A sub makes fresh arrays.
my %CASE = (
    legendre_column => [
        sub { return ( [ 0, 0.25, [ (0) x 4 ] ], [2] ) },
        sub { return ( [ 2, -0.5, [ (0) x 3 ] ], [2] ) },
    ],
    legendre_value => [
        sub { return ( [ 0, 5, 0.25, [0] ], [3] ) },
        sub { return ( [ 2, 7, -0.5, [0] ], [3] ) },
    ],
    gauss_legendre_rings => [
        sub { return ( [ [ (0) x 3 ], [ (0) x 3 ] ], [ 0, 1 ] ) },
        sub { return ( [ [ (0) x 4 ], [ (0) x 4 ] ], [ 0, 1 ] ) },
    ],
    polar => [
        sub { return ( [ [ 1.0,  2.0 ], [ 0.01, 0.02, 0.003 ] ], [] ) },
        sub { return ( [ [ -3.0, 0.5 ], [ 0.1,  0.2,  -0.01 ] ], [] ) },
    ],
    wigner_d => [
        sub { return ( [ 1, 0.7, [ (0) x 9 ] ],  [2] ) },
        sub { return ( [ 2, 1.1, [ (0) x 25 ] ], [2] ) },
    ],
    rotate => [
        sub { return ( [ [@COEF1], 1,  0.3, 0.7, -0.2, [ (0) x 13 ] ], [0] ) },
        sub { return ( [ [@COEF2], 2, -0.4, 1.2,  0.9, [ (0) x 31 ] ], [0] ) },
    ],
    rotate_u => [
        sub {
            return ( [ [@COEF1], [0.1], 1, 0.3, 0.7, -0.2, [ (0) x 9 ], [ (0) x 13 ] ], [ 0, 6 ] );
        },
        sub {
            return ( [ [@COEF2], [@SD2], 2, -0.4, 1.2, 0.9, [ (0) x 18 ], [ (0) x 31 ] ],
                [ 0, 6 ] );
        },
    ],
    power_spectrum => [
        sub { return ( [ [@COEF1], 1, [ (0) x 2 ] ], [2] ) },
        sub { return ( [ [@COEF2], 2, [ (0) x 3 ] ], [2] ) },
    ],
    power_spectrum_u => [
        sub {
            return ( [ [@COEF1], [0.1], 1, [ (0) x 2 ], [ (0) x 2 ], [ (0) x 2 ] ], [ 3, 4, 5 ] );
        },
        sub {
            return ( [ [@COEF2], [@SD2], 2, [ (0) x 3 ], [ (0) x 3 ], [ (0) x 3 ] ], [ 3, 4, 5 ] );
        },
    ],
);

my @POLAR_KEYS = qw(amplitude amplitude_std_dev phase phase_std_dev);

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
            my ( $args, $outs ) = $CASE{$base}[$i]->();
            my $got  = &{"Math::RiceMath::Sht::$name"}( @{$args} );
            my @flat = $base eq 'polar' ? @{$got}{@POLAR_KEYS} : map { @{ $args->[$_] } } @{$outs};
            is( bits( $fmt, @flat ),
                join( q{}, @{ $EXPECT{$name}[$i] } ),
                "$name case $i has the Rust bits"
            );
        }
    }
}
use strict 'refs';

# Error fields match the C detail, including both sizes for each float type.
my @ERROR = (
    [   legendre => sub { legendre_value( 0, 3, 2.0, [0] ) },
        'Invalid', 1, 'x', 'must be finite and in [-1, 1]'
    ],
    [   quadrature => sub { gauss_legendre_rings( [ 0, 0 ], [0] ) },
        'Length', 2, 'weights', 'length 1, expected 2'
    ],
    [   uncertainty => sub { polar( [ 'NaN', 0 ], [ 1, 1, 0 ] ) },
        'Invalid', 1, 'value', 'must be finite'
    ],
    [ rotation => sub { wigner_d( 2, 0.5, [0] ) }, 'Length', 2, 'out', 'length 1, expected 25' ],
    [   quadrature_f32 => sub { gauss_legendre_rings_f32( [ 0, 0 ], [0] ) },
        'Length', 2, 'weights', 'length 1, expected 2'
    ],
    [   rotation_f32 => sub { wigner_d_f32( 2, 0.5, [0] ) },
        'Length', 2, 'out', 'length 1, expected 25'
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
    like(
        "$err",
        qr/\A\Q$kind\E:[ ]field[ ]\Q$field\E/x,
        "$module error stringifies to its message"
    );
}

# Every exported name has POD.
open my $fh, '<', "${base}lib/Math/RiceMath/Sht.pm" or croak "Sht.pm: $!";
my $source = do { local $/ = undef; <$fh> };
close $fh;
for my $name (@Math::RiceMath::Sht::EXPORT_OK) {
    like( $source, qr/^=head2[ ]\Q$name\E\(/mx, "$name has POD" );
}
cmp_ok( scalar @Math::RiceMath::Sht::EXPORT_OK,
    '>=', 18, 'nine functions and nine _f32 twins of part 2 are exported' );

done_testing;

1;
