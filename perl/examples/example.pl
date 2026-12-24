package main;
use strict;
use warnings;
use Math::RiceMath::Sht qw(
    legendre_value gauss_legendre_rings polar equal_area_pixels spin_coefficient_index
);

my @value = (0);
legendre_value( 0, 2, 0.5, \@value );
printf "legendre_value(0, 2, 0.5) = %.6f\n", $value[0];

my @cosine = (0) x 3;
my @weight = (0) x 3;
gauss_legendre_rings( \@cosine, \@weight );
printf "weight sum of 3 rings = %.6f\n", $weight[0] + $weight[1] + $weight[2];

my $polar = polar( [ 3, 4 ], [ 0, 0, 0 ] );
printf "polar(3+4i) amplitude = %.6f\n", $polar->{amplitude};

printf "equal_area_pixels(4) = %d\n",            equal_area_pixels(4);
printf "spin_coefficient_index(3, 2, 1) = %d\n", spin_coefficient_index( 3, 2, 1 );

my $ok    = eval { legendre_value( 0, 3, 2.0, [0] ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Sht::Error::Invalid') ) {
    print "caught: $error\n";
}

1;
