package Math::RiceMath::Sht;

use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Sht::FFI;

our $VERSION = '0.1.0';

# One line for each public function: name, then the argument names with their kinds.
#   size, real, int: a number.  ir, ic, icv: an input array ref of reals, of
#   flat complex pairs (re, im) or of flat triples (re, im, covariance).
#   grid: [kind, count, longitudes].  bufs: a hash ref of the buffers of spin_analysis_refined.
#   hr, hs: a hidden output that the sub returns (a real or a size).
#   or, oc, ocv: an output array ref that the call fills.  cx, cv: a scalar complex
#   [re, im] or complex variance [re, im, covariance].  op: the result hash (hidden).
my @TABLE = (
    [ legendre_column => [ [ m => 'size' ], [ cosine => 'real' ], [ out => 'or' ] ] ],
    [   legendre_value =>
            [ [ m => 'size' ], [ degree => 'size' ], [ x => 'real' ], [ out => 'or' ] ]
    ],
    [ gauss_legendre_rings => [ [ cosines => 'or' ], [ weights => 'or' ] ] ],
    [ polar    => [ [ value => 'cx' ],   [ variance => 'cv' ],   [ out => 'op' ] ] ],
    [ wigner_d => [ [ l     => 'size' ], [ beta     => 'real' ], [ out => 'or' ] ] ],
    [   rotate => [
            [ coefficients => 'oc' ],
            [ top          => 'size' ],
            [ alpha        => 'real' ],
            [ beta         => 'real' ],
            [ gamma        => 'real' ],
            [ scratch      => 'or' ],
        ],
    ],
    [   rotate_u => [
            [ coefficients => 'oc' ],
            [ std_dev      => 'ir' ],
            [ top          => 'size' ],
            [ alpha        => 'real' ],
            [ beta         => 'real' ],
            [ gamma        => 'real' ],
            [ uncertainty  => 'ocv' ],
            [ scratch      => 'or' ],
        ],
    ],
    [ power_spectrum => [ [ coefficients => 'ic' ], [ top => 'size' ], [ out => 'or' ] ] ],
    [   power_spectrum_u => [
            [ coefficients => 'ic' ],
            [ std_dev      => 'ir' ],
            [ top          => 'size' ],
            [ out          => 'or' ],
            [ uncertainty  => 'or' ],
            [ noise_bias   => 'or' ],
        ],
    ],
    [ spin_column => [ [ spin => 'int' ], [ m => 'int' ], [ theta => 'real' ], [ out => 'or' ] ] ],
    [   spin_value => [
            [ spin   => 'int' ],
            [ m      => 'int' ],
            [ degree => 'size' ],
            [ theta  => 'real' ],
            [ out    => 'hr' ],
        ],
    ],
    [ equal_area_rings  => [ [ n_side => 'size' ], [ out => 'or' ] ] ],
    [ spin_scratch_len  => [ [ top    => 'size' ], [ out => 'hs' ] ] ],
    [ equal_area_pixels => [ [ n_side => 'size' ], [ out => 'hs' ] ] ],
    [   spin_coefficient_index =>
            [ [ top => 'size' ], [ l => 'size' ], [ m => 'int' ], [ out => 'hs' ] ]
    ],
    [   spin_synthesis => [
            [ spin         => 'int' ],
            [ coefficients => 'ic' ],
            [ top          => 'size' ],
            [ n_side       => 'size' ],
            [ map          => 'oc' ],
            [ scratch      => 'or' ],
        ],
    ],
    [   spin_analysis => [
            [ spin         => 'int' ],
            [ map          => 'ic' ],
            [ n_side       => 'size' ],
            [ top          => 'size' ],
            [ coefficients => 'oc' ],
            [ scratch      => 'or' ],
        ],
    ],
    [   spin_analysis_refined => [
            [ spin         => 'int' ],
            [ map          => 'ic' ],
            [ n_side       => 'size' ],
            [ top          => 'size' ],
            [ iterations   => 'size' ],
            [ coefficients => 'oc' ],
            [ buffers      => 'bufs' ],
        ],
    ],
    [   spin_synthesis_u => [
            [ spin         => 'int' ],
            [ coefficients => 'ic' ],
            [ std_dev      => 'ir' ],
            [ top          => 'size' ],
            [ n_side       => 'size' ],
            [ map          => 'oc' ],
            [ variance     => 'ocv' ],
            [ scratch      => 'or' ],
        ],
    ],
    [   spin_analysis_u => [
            [ spin         => 'int' ],
            [ map          => 'ic' ],
            [ std_dev      => 'ir' ],
            [ n_side       => 'size' ],
            [ top          => 'size' ],
            [ coefficients => 'oc' ],
            [ variance     => 'ocv' ],
            [ scratch      => 'or' ],
        ],
    ],
    [ ring_weights => [ [ rings => 'grid' ], [ cosines => 'or' ], [ weights => 'or' ] ] ],
    [   coefficient_index =>
            [ [ top => 'size' ], [ l => 'size' ], [ m => 'size' ], [ out => 'hs' ] ]
    ],
    [   synthesis_at => [
            [ coefficients => 'ic' ],
            [ top          => 'size' ],
            [ longitude    => 'real' ],
            [ cosine       => 'real' ],
            [ out          => 'hr' ],
        ],
    ],
    [   synthesis => [
            [ coefficients => 'ic' ],
            [ top          => 'size' ],
            [ grid         => 'grid' ],
            [ map          => 'or' ],
            [ scratch      => 'or' ],
        ],
    ],
    [   analysis => [
            [ map          => 'ir' ],
            [ grid         => 'grid' ],
            [ top          => 'size' ],
            [ coefficients => 'oc' ],
            [ scratch      => 'or' ],
        ],
    ],
    [   synthesis_u => [
            [ coefficients => 'ic' ],
            [ std_dev      => 'ir' ],
            [ top          => 'size' ],
            [ grid         => 'grid' ],
            [ map          => 'or' ],
            [ uncertainty  => 'or' ],
            [ scratch      => 'or' ],
        ],
    ],
    [   analysis_u => [
            [ map          => 'ir' ],
            [ std_dev      => 'ir' ],
            [ grid         => 'grid' ],
            [ top          => 'size' ],
            [ coefficients => 'oc' ],
            [ variance     => 'ocv' ],
            [ scratch      => 'or' ],
        ],
    ],
    [ vector_work_len => [ [ top => 'size' ], [ n_side => 'size' ], [ out => 'hs' ], ], ],
    [   vector_synthesis => [
            [ gradient => 'ic' ],
            [ curl     => 'ic' ],
            [ top      => 'size' ],
            [ radius   => 'real' ],
            [ n_side   => 'size' ],
            [ north    => 'or' ],
            [ east     => 'or' ],
            [ work     => 'oc' ],
            [ scratch  => 'or' ],
        ],
    ],
    [   gradient_field => [
            [ coefficients => 'ic' ],
            [ top          => 'size' ],
            [ radius       => 'real' ],
            [ n_side       => 'size' ],
            [ north        => 'or' ],
            [ east         => 'or' ],
            [ work         => 'oc' ],
            [ scratch      => 'or' ],
        ],
    ],
    [   vector_analysis => [
            [ north      => 'ir' ],
            [ east       => 'ir' ],
            [ n_side     => 'size' ],
            [ top        => 'size' ],
            [ radius     => 'real' ],
            [ iterations => 'size' ],
            [ gradient   => 'oc' ],
            [ curl       => 'oc' ],
            [ work       => 'oc' ],
            [ scratch    => 'or' ],
        ],
    ],
    [   divergence => [
            [ north      => 'ir' ],
            [ east       => 'ir' ],
            [ n_side     => 'size' ],
            [ top        => 'size' ],
            [ radius     => 'real' ],
            [ iterations => 'size' ],
            [ out        => 'oc' ],
            [ work       => 'oc' ],
            [ scratch    => 'or' ],
        ],
    ],
    [   vertical_curl => [
            [ north      => 'ir' ],
            [ east       => 'ir' ],
            [ n_side     => 'size' ],
            [ top        => 'size' ],
            [ radius     => 'real' ],
            [ iterations => 'size' ],
            [ out        => 'oc' ],
            [ work       => 'oc' ],
            [ scratch    => 'or' ],
        ],
    ],
    [ laplacian => [ [ coefficients => 'oc' ], [ top => 'size' ], [ radius => 'real' ], ], ],
    [   laplacian_u => [
            [ coefficients => 'oc' ],
            [ std_dev      => 'ir' ],
            [ top          => 'size' ],
            [ radius       => 'real' ],
            [ uncertainty  => 'ocv' ],
        ],
    ],
    [   inverse_laplacian => [ [ coefficients => 'oc' ], [ top => 'size' ], [ radius => 'real' ], ],
    ],
    [   inverse_laplacian_u => [
            [ coefficients => 'oc' ],
            [ std_dev      => 'ir' ],
            [ top          => 'size' ],
            [ radius       => 'real' ],
            [ uncertainty  => 'ocv' ],
        ],
    ],
    [   gaussian_smooth => [
            [ coefficients => 'oc' ],
            [ top          => 'size' ],
            [ radius       => 'real' ],
            [ sigma        => 'real' ],
        ],
    ],
    [   gaussian_smooth_u => [
            [ coefficients => 'oc' ],
            [ std_dev      => 'ir' ],
            [ top          => 'size' ],
            [ radius       => 'real' ],
            [ sigma        => 'real' ],
            [ uncertainty  => 'ocv' ],
        ],
    ],
    [   wigner_3j => [
            [ j1  => 'size' ],
            [ j2  => 'size' ],
            [ j3  => 'size' ],
            [ m1  => 'ssize' ],
            [ m2  => 'ssize' ],
            [ m3  => 'ssize' ],
            [ out => 'hr' ],
        ],
    ],
    [   wigner_3j_range => [
            [ j1  => 'size' ],
            [ j2  => 'size' ],
            [ m1  => 'ssize' ],
            [ m2  => 'ssize' ],
            [ out => 'os' ],
        ],
    ],
    [   wigner_3j_all => [
            [ j1    => 'size' ],
            [ j2    => 'size' ],
            [ m1    => 'ssize' ],
            [ m2    => 'ssize' ],
            [ out   => 'or' ],
            [ first => 'os' ],
        ],
    ],
    [   clebsch_gordan => [
            [ j1  => 'size' ],
            [ m1  => 'ssize' ],
            [ j2  => 'size' ],
            [ m2  => 'ssize' ],
            [ j   => 'size' ],
            [ m   => 'ssize' ],
            [ out => 'hr' ],
        ],
    ],
    [   gaunt => [
            [ l1  => 'size' ],
            [ l2  => 'size' ],
            [ l3  => 'size' ],
            [ m1  => 'ssize' ],
            [ m2  => 'ssize' ],
            [ m3  => 'ssize' ],
            [ out => 'hr' ],
        ],
    ],
    [ mask_coupling => [ [ w => 'ir' ], [ top => 'size' ], [ out => 'or' ], ], ],
    [ bin_matrix    => [ [ m => 'ir' ], [ top => 'size' ], [ edges => 'is' ], [ out => 'or' ], ], ],
    [ bin_spectrum  => [ [ c => 'ir' ], [ edges => 'is' ], [ out => 'or' ], ], ],
    [ decouple_work_len => [ [ n => 'size' ], [ out => 'hs' ], ], ],
    [   decouple =>
            [ [ k => 'ir' ], [ n => 'size' ], [ c => 'ir' ], [ work => 'ow' ], [ out => 'or' ], ],
    ],
    [   decouple_u => [
            [ k           => 'ir' ],
            [ n           => 'size' ],
            [ c           => 'ir' ],
            [ std_dev     => 'ir' ],
            [ work        => 'ow' ],
            [ out         => 'or' ],
            [ uncertainty => 'or' ],
        ],
    ],
    [   apodised_cap =>
            [ [ theta => 'real' ], [ radius => 'real' ], [ width => 'real' ], [ out => 'hr' ], ],
    ],
    [ apodised_cap_work_len => [ [ top => 'size' ], [ out => 'hs' ], ], ],
    [   apodised_cap_spectrum => [
            [ radius => 'real' ],
            [ width  => 'real' ],
            [ top    => 'size' ],
            [ work   => 'ow' ],
            [ out    => 'or' ],
        ],
    ],
);

our @EXPORT_OK;

# Hidden kinds: the caller does not pass them. op gives a hash, hr a real, hs a size.
my %HIDDEN     = ( op => 1,    hr => 1, hs => 1 );
my %FFI_KIND   = ( hr => 'or', hs => 'os' );
my @BUFFER_KEY = ( [ residual => 'oc' ], [ delta => 'oc' ], [ scratch => 'or' ] );

# The spec for the FFI layer: a bufs item gives three arrays, hidden kinds become arrays.
sub _ffi_spec {
    my ($spec) = @_;
    my @flat;
    for my $item ( @{$spec} ) {
        my ( $name, $kind ) = @{$item};
        push @flat, $kind eq 'bufs' ? @BUFFER_KEY : [ $name, $FFI_KIND{$kind} // $kind ];
    }
    return \@flat;
}

# The FFI values for one call: the user values in order, a fresh array for a hidden kind.
sub _ffi_values {
    my ( $name, $spec, $values ) = @_;
    my @all;
    for my $item ( @{$spec} ) {
        my $kind = $item->[1];
        if    ( $kind eq 'op' )                  { push @all, [ 0, 0, 0, 0 ] }
        elsif ( $kind eq 'hr' || $kind eq 'hs' ) { push @all, [0] }
        elsif ( $kind eq 'bufs' ) {
            my $given = shift @{$values};
            croak "$name: buffers must be a hash reference" if ref $given ne 'HASH';
            for my $key (@BUFFER_KEY) {
                croak "$name: buffers needs the key $key->[0]" if !exists $given->{ $key->[0] };
                push @all, $given->{ $key->[0] };
            }
        }
        else { push @all, shift @{$values} }
    }
    return \@all;
}

sub _make {
    my ( $name, $cname, $type, $spec ) = @_;
    my $want     = grep { !$HIDDEN{ $_->[1] } } @{$spec};
    my ($hidden) = grep { $HIDDEN{ $_->[1] } } @{$spec};
    my $ffi_spec = _ffi_spec($spec);
    return sub {
        croak "$name: $want arguments expected" if @_ != $want;
        my $all = _ffi_values( $name, $spec, [@_] );
        Math::RiceMath::Sht::FFI::call( $cname, $type, $ffi_spec, $all );
        return 1             if !$hidden;
        return $all->[-1][0] if $hidden->[1] ne 'op';
        my %result;
        @result{qw(amplitude amplitude_std_dev phase phase_std_dev)} = @{ $all->[-1] };
        return \%result;
    };
}

for my $entry (@TABLE) {
    my ( $base, $spec ) = @{$entry};
    for my $variant ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
        my ( $suffix, $type ) = @{$variant};
        my $name = "$base$suffix";
        no strict 'refs';    ## no critic (ProhibitNoStrict) -- the table makes each sub
        *{$name} = _make( $name, "rm_sht_$name", $type, $spec );
        push @EXPORT_OK, $name;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Sht - Perl binding of the RiceMath spherical harmonic transform library

=head1 SYNOPSIS

    use Math::RiceMath::Sht qw(legendre_value);

    my @out = (0);
    legendre_value( 0, 4, 0.5, \@out );

=head1 DESCRIPTION

This module binds the C library of the ricemath-sht-capi crate with FFI::Platypus.
Set C<RICEMATH_SHT_LIB> to the path of the library, or build it in C<target/release>.
Each function has an C<_f32> twin that uses float.
Output arguments are array references that the call fills in place.
A complex array is a flat list of re, im pairs.
A complex variance array is a flat list of re, im, covariance triples.
Each function returns 1, except C<polar>, which returns a hash ref.
A function with a single scalar result (C<spin_value>, C<spin_scratch_len>, C<equal_area_pixels>,
C<spin_coefficient_index>, C<coefficient_index>, C<synthesis_at>) returns that number.
A grid is C<[kind, count, longitudes]>; a missing longitudes value is 0.

=head1 FUNCTIONS

=head2 legendre_column( m, cosine, out )

Fills C<out> with the normalized associated Legendre column of order C<m>.

=head2 legendre_column_f32( m, cosine, out )

The float twin of C<legendre_column>.

=head2 legendre_value( m, degree, x, out )

Puts one normalized associated Legendre value in C<out>.

=head2 legendre_value_f32( m, degree, x, out )

The float twin of C<legendre_value>.

=head2 gauss_legendre_rings( cosines, weights )

Fills the Gauss-Legendre nodes and weights. The length of C<cosines> sets the ring count.

=head2 gauss_legendre_rings_f32( cosines, weights )

The float twin of C<gauss_legendre_rings>.

=head2 polar( value, variance )

Gives the polar form of a complex value as a hash ref with the keys
C<amplitude>, C<amplitude_std_dev>, C<phase> and C<phase_std_dev>.
C<value> is C<[re, im]>. C<variance> is C<[re, im, covariance]>.

=head2 polar_f32( value, variance )

The float twin of C<polar>.

=head2 wigner_d( l, beta, out )

Fills C<out> with the Wigner d matrix of degree C<l>.

=head2 wigner_d_f32( l, beta, out )

The float twin of C<wigner_d>.

=head2 rotate( coefficients, top, alpha, beta, gamma, scratch )

Rotates the coefficients in place by the Euler angles.

=head2 rotate_f32( coefficients, top, alpha, beta, gamma, scratch )

The float twin of C<rotate>.

=head2 rotate_u( coefficients, std_dev, top, alpha, beta, gamma, uncertainty, scratch )

Rotates the coefficients in place and gives the covariance in C<uncertainty>.

=head2 rotate_u_f32( coefficients, std_dev, top, alpha, beta, gamma, uncertainty, scratch )

The float twin of C<rotate_u>.

=head2 power_spectrum( coefficients, top, out )

Fills C<out> with the power for each degree.

=head2 power_spectrum_f32( coefficients, top, out )

The float twin of C<power_spectrum>.

=head2 power_spectrum_u( coefficients, std_dev, top, out, uncertainty, noise_bias )

Fills the power, its uncertainty and the noise bias for each degree.

=head2 power_spectrum_u_f32( coefficients, std_dev, top, out, uncertainty, noise_bias )

The float twin of C<power_spectrum_u>.

=head2 spin_column( spin, m, theta, out )

Fills C<out> (one value) with the spin-weighted function of order C<m> at colatitude C<theta>.

=head2 spin_column_f32( spin, m, theta, out )

The float twin of C<spin_column>.

=head2 spin_value( spin, m, degree, theta )

Returns the spin-weighted function of one degree.

=head2 spin_value_f32( spin, m, degree, theta )

The float twin of C<spin_value>.

=head2 equal_area_rings( n_side, out )

Fills C<out> with three values for each of the C<4 n_side - 1> rings: the cosine of the colatitude, the pixel count and the first longitude.

=head2 equal_area_rings_f32( n_side, out )

The float twin of C<equal_area_rings>.

=head2 spin_scratch_len( top )

Returns the scratch length that the spin transforms need for C<top>.

=head2 spin_scratch_len_f32( top )

The float twin of C<spin_scratch_len>.

=head2 equal_area_pixels( n_side )

Returns the pixel count C<12 n_side**2> of the equal-area grid.

=head2 equal_area_pixels_f32( n_side )

The float twin of C<equal_area_pixels>.

=head2 spin_coefficient_index( top, l, m )

Returns the index of degree C<l> and signed order C<m> in a spin coefficient array.

=head2 spin_coefficient_index_f32( top, l, m )

The float twin of C<spin_coefficient_index>.

=head2 spin_synthesis( spin, coefficients, top, n_side, map, scratch )

Fills the complex C<map> of the equal-area grid from the coefficients.

=head2 spin_synthesis_f32( spin, coefficients, top, n_side, map, scratch )

The float twin of C<spin_synthesis>.

=head2 spin_analysis( spin, map, n_side, top, coefficients, scratch )

Fills the coefficients from the complex C<map> of the equal-area grid.

=head2 spin_analysis_f32( spin, map, n_side, top, coefficients, scratch )

The float twin of C<spin_analysis>.

=head2 spin_analysis_refined( spin, map, n_side, top, iterations, coefficients, buffers )

Analyzes like C<spin_analysis> and repeats on the residual. C<buffers> is a hash ref with the array refs C<residual>, C<delta> and C<scratch>.

=head2 spin_analysis_refined_f32( spin, map, n_side, top, iterations, coefficients, buffers )

The float twin of C<spin_analysis_refined>.

=head2 spin_synthesis_u( spin, coefficients, std_dev, top, n_side, map, variance, scratch )

Synthesizes the map and gives its complex variance triples in C<variance>.

=head2 spin_synthesis_u_f32( spin, coefficients, std_dev, top, n_side, map, variance, scratch )

The float twin of C<spin_synthesis_u>.

=head2 spin_analysis_u( spin, map, std_dev, n_side, top, coefficients, variance, scratch )

Analyzes the map and gives the complex variance triples of the coefficients in C<variance>.

=head2 spin_analysis_u_f32( spin, map, std_dev, n_side, top, coefficients, variance, scratch )

The float twin of C<spin_analysis_u>.

=head2 ring_weights( rings, cosines, weights )

Fills the ring cosines and weights. C<rings> is C<[kind, count]>: kind 0 Gauss-Legendre, 1 Clenshaw-Curtis, 2 Fejer, 3 Driscoll-Healy.

=head2 ring_weights_f32( rings, cosines, weights )

The float twin of C<ring_weights>.

=head2 coefficient_index( top, l, m )

Returns the index of degree C<l> and order C<m> in a real coefficient array.

=head2 coefficient_index_f32( top, l, m )

The float twin of C<coefficient_index>.

=head2 synthesis_at( coefficients, top, longitude, cosine )

Returns the value of the real map at one point.

=head2 synthesis_at_f32( coefficients, top, longitude, cosine )

The float twin of C<synthesis_at>.

=head2 synthesis( coefficients, top, grid, map, scratch )

Fills the real C<map> from the coefficients. C<grid> is C<[kind, count, longitudes]>.

=head2 synthesis_f32( coefficients, top, grid, map, scratch )

The float twin of C<synthesis>.

=head2 analysis( map, grid, top, coefficients, scratch )

Fills the coefficients from the real C<map>.

=head2 analysis_f32( map, grid, top, coefficients, scratch )

The float twin of C<analysis>.

=head2 synthesis_u( coefficients, std_dev, top, grid, map, uncertainty, scratch )

Synthesizes the map and gives its standard uncertainty in C<uncertainty>.

=head2 synthesis_u_f32( coefficients, std_dev, top, grid, map, uncertainty, scratch )

The float twin of C<synthesis_u>.

=head2 analysis_u( map, std_dev, grid, top, coefficients, variance, scratch )

Analyzes the map and gives the complex variance triples of the coefficients in C<variance>.

=head2 analysis_u_f32( map, std_dev, grid, top, coefficients, variance, scratch )

The float twin of C<analysis_u>.

=head2 vector_work_len( top, n_side )

Gives the complex work length of the vector functions as a number.

=head2 vector_work_len_f32( top, n_side )

The float twin of C<vector_work_len>.

=head2 vector_synthesis( gradient, curl, top, radius, n_side, north, east, work, scratch )

Fills C<north> and C<east> with the wind map of the gradient and curl coefficients. C<radius> is the sphere radius in any length unit. C<work> and C<scratch> are caller buffers.

=head2 vector_synthesis_f32( gradient, curl, top, radius, n_side, north, east, work, scratch )

The float twin of C<vector_synthesis>.

=head2 gradient_field( coefficients, top, radius, n_side, north, east, work, scratch )

Fills C<north> and C<east> with the gradient of a scalar field.

=head2 gradient_field_f32( coefficients, top, radius, n_side, north, east, work, scratch )

The float twin of C<gradient_field>.

=head2 vector_analysis( north, east, n_side, top, radius, iterations, gradient, curl, work, scratch )

Fills C<gradient> and C<curl> with the coefficients of a wind map. C<iterations> sets the refinement count.

=head2 vector_analysis_f32( north, east, n_side, top, radius, iterations, gradient, curl, work, scratch )

The float twin of C<vector_analysis>.

=head2 divergence( north, east, n_side, top, radius, iterations, out, work, scratch )

Fills C<out> with the coefficients of the divergence of a wind map.

=head2 divergence_f32( north, east, n_side, top, radius, iterations, out, work, scratch )

The float twin of C<divergence>.

=head2 vertical_curl( north, east, n_side, top, radius, iterations, out, work, scratch )

Fills C<out> with the coefficients of the vertical curl of a wind map.

=head2 vertical_curl_f32( north, east, n_side, top, radius, iterations, out, work, scratch )

The float twin of C<vertical_curl>.

=head2 laplacian( coefficients, top, radius )

Multiplies each coefficient by the Laplace eigenvalue, in place.

=head2 laplacian_f32( coefficients, top, radius )

The float twin of C<laplacian>.

=head2 laplacian_u( coefficients, std_dev, top, radius, uncertainty )

Like C<laplacian>, and fills C<uncertainty> with exact variances.

=head2 laplacian_u_f32( coefficients, std_dev, top, radius, uncertainty )

The float twin of C<laplacian_u>.

=head2 inverse_laplacian( coefficients, top, radius )

Divides each coefficient by the Laplace eigenvalue, in place. Degree 0 becomes zero.

=head2 inverse_laplacian_f32( coefficients, top, radius )

The float twin of C<inverse_laplacian>.

=head2 inverse_laplacian_u( coefficients, std_dev, top, radius, uncertainty )

Like C<inverse_laplacian>, and fills C<uncertainty> with exact variances.

=head2 inverse_laplacian_u_f32( coefficients, std_dev, top, radius, uncertainty )

The float twin of C<inverse_laplacian_u>.

=head2 gaussian_smooth( coefficients, top, radius, sigma )

Smooths the coefficients with a Gaussian of width C<sigma> in radians, in place.

=head2 gaussian_smooth_f32( coefficients, top, radius, sigma )

The float twin of C<gaussian_smooth>.

=head2 gaussian_smooth_u( coefficients, std_dev, top, radius, sigma, uncertainty )

Like C<gaussian_smooth>, and fills C<uncertainty> with exact variances.

=head2 gaussian_smooth_u_f32( coefficients, std_dev, top, radius, sigma, uncertainty )

The float twin of C<gaussian_smooth_u>.

=head2 wigner_3j( j1, j2, j3, m1, m2, m3 )

Gives one Wigner 3j symbol. A forbidden combination gives 0.

=head2 wigner_3j_f32( j1, j2, j3, m1, m2, m3 )

The float twin of C<wigner_3j>.

=head2 wigner_3j_range( j1, j2, m1, m2, out )

Fills C<out> with two sizes: the smallest j3 and the count of j3 values.

=head2 wigner_3j_range_f32( j1, j2, m1, m2, out )

The float twin of C<wigner_3j_range>.

=head2 wigner_3j_all( j1, j2, m1, m2, out, first )

Fills C<out> with the symbols for every j3. C<first> receives the smallest j3.

=head2 wigner_3j_all_f32( j1, j2, m1, m2, out, first )

The float twin of C<wigner_3j_all>.

=head2 clebsch_gordan( j1, m1, j2, m2, j, m )

Gives one Clebsch-Gordan coefficient.

=head2 clebsch_gordan_f32( j1, m1, j2, m2, j, m )

The float twin of C<clebsch_gordan>.

=head2 gaunt( l1, l2, l3, m1, m2, m3 )

Gives the Gaunt coefficient of three spherical harmonics.

=head2 gaunt_f32( l1, l2, l3, m1, m2, m3 )

The float twin of C<gaunt>.

=head2 mask_coupling( w, top, out )

Fills C<out> with the (top+1)**2 mode-coupling matrix of a mask power spectrum C<w>, row by row.

=head2 mask_coupling_f32( w, top, out )

The float twin of C<mask_coupling>.

=head2 bin_matrix( m, top, edges, out )

Bins a coupling matrix by the degree C<edges>.

=head2 bin_matrix_f32( m, top, edges, out )

The float twin of C<bin_matrix>.

=head2 bin_spectrum( c, edges, out )

Averages a spectrum over the degree C<edges>.

=head2 bin_spectrum_f32( c, edges, out )

The float twin of C<bin_spectrum>.

=head2 decouple_work_len( n )

Gives the work length of C<decouple> as a number.

=head2 decouple_work_len_f32( n )

The float twin of C<decouple_work_len>.

=head2 decouple( k, n, c, work, out )

Solves the binned coupling matrix for the sky spectrum. A matrix that cannot be solved throws an input error naming C<k>.

=head2 decouple_f32( k, n, c, work, out )

The float twin of C<decouple>.

=head2 decouple_u( k, n, c, std_dev, work, out, uncertainty )

Like C<decouple>, and fills C<uncertainty> with the standard deviation of the result.

=head2 decouple_u_f32( k, n, c, std_dev, work, out, uncertainty )

The float twin of C<decouple_u>.

=head2 apodised_cap( theta, radius, width )

Gives the value of the apodised cap mask at the colatitude C<theta>.

=head2 apodised_cap_f32( theta, radius, width )

The float twin of C<apodised_cap>.

=head2 apodised_cap_work_len( top )

Gives the work length of C<apodised_cap_spectrum> as a number.

=head2 apodised_cap_work_len_f32( top )

The float twin of C<apodised_cap_work_len>.

=head2 apodised_cap_spectrum( radius, width, top, work, out )

Fills C<out> with the power spectrum of an apodised cap mask.

=head2 apodised_cap_spectrum_f32( radius, width, top, work, out )

The float twin of C<apodised_cap_spectrum>.

=head1 ERRORS

A C status that is not zero throws an object of a subclass of
L<Math::RiceMath::Sht::Error>: Invalid, Length, Overflow, Null or Internal.
The object has the fields C<status>, C<kind>, C<kind_name>, C<field> and C<reason>
of the C detail. A missing library throws C<Math::RiceMath::Sht::Error::LibraryNotFound>.
A wrong argument count or a non-array reference dies with a message.

=head1 LICENSE

MIT OR Apache-2.0

=cut
