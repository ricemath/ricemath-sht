package Math::RiceMath::Sht;

use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Sht::FFI;

our $VERSION = '0.0.0';

# One line for each public function: name, then the argument names with their kinds.
#   size, real, int: a number.  ir, ic, icv: an input array ref of reals, of
#   flat complex pairs (re, im) or of flat triples (re, im, covariance).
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
);

our @EXPORT_OK;

sub _make {
    my ( $name, $cname, $type, $spec ) = @_;
    my @user       = grep { $_->[1] ne 'op' } @{$spec};
    my $want       = scalar @user;
    my $has_result = grep { $_->[1] eq 'op' } @{$spec};
    return sub {
        croak "$name: $want arguments expected" if @_ != $want;
        my @values = @_;
        my @all;
        for my $item ( @{$spec} ) {
            push @all, $item->[1] eq 'op' ? [ 0, 0, 0, 0 ] : shift @values;
        }
        Math::RiceMath::Sht::FFI::call( $cname, $type, $spec, \@all );
        return 1 if !$has_result;
        my %result;
        @result{qw(amplitude amplitude_std_dev phase phase_std_dev)} = @{ $all[-1] };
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

=head1 ERRORS

A C status that is not zero throws an object of a subclass of
L<Math::RiceMath::Sht::Error>: Invalid, Length, Overflow, Null or Internal.
The object has the fields C<status>, C<kind>, C<kind_name>, C<field> and C<reason>
of the C detail. A missing library throws C<Math::RiceMath::Sht::Error::LibraryNotFound>.
A wrong argument count or a non-array reference dies with a message.

=head1 LICENSE

MIT OR Apache-2.0

=cut
