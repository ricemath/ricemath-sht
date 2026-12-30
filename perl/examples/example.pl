package main;
use strict;
use warnings;
use Math::RiceMath::Sht qw(
    legendre_value gauss_legendre_rings polar equal_area_pixels spin_coefficient_index
    wigner_3j vector_work_len laplacian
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

printf "wigner_3j(1, 1, 0, 0, 0, 0) = %.6f\n", wigner_3j( 1, 1, 0, 0, 0, 0 );
printf "vector_work_len(1, 1) = %d\n",         vector_work_len( 1, 1 );

my @coefficients = ( 0, 0, 1, 0, 0, 0 );
laplacian( \@coefficients, 1, 2.0 );
printf "laplacian degree 1 = %.6f\n", $coefficients[2];

my $ok    = eval { legendre_value( 0, 3, 2.0, [0] ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Sht::Error::Invalid') ) {
    print "caught: $error\n";
}

1;

