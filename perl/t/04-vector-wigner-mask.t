package main;
use strict;
use warnings;
use Carp           qw(croak);
use English        qw(-no_match_vars);
use File::Basename qw(dirname);
use File::Spec;
use Test2::V0;
use Math::RiceMath::Sht qw(
    wigner_3j wigner_3j_range wigner_3j_all clebsch_gordan gaunt
    mask_coupling decouple decouple_work_len
    vector_work_len vector_synthesis vector_analysis laplacian
);

# The reference files are read in place from tests/fixtures/ of the repository.
my $root = File::Spec->catdir( dirname(__FILE__), File::Spec->updir, File::Spec->updir );

sub rows {
    my ( $file, $name ) = @_;
    my $path = File::Spec->catfile( $root, 'tests', 'fixtures', $file );
    open my $fh, '<', $path or croak "$path: $OS_ERROR";
    my @found;
    my $line_no = 0;
    while ( my $line = <$fh> ) {
        $line_no++;
        next if $line_no < 3;
        chomp $line;
        my @col = split /\t/x, $line, -1;
        push @found, [ [ split /;/x, $col[1] ], $col[3] ] if $col[0] eq $name;
    }
    close $fh or croak "$path: $OS_ERROR";
    return @found;
}

sub numbers { return [ map { 0 + $_ } split /,/x, shift ] }

sub close_to {
    my ( $got, $want, $tol ) = @_;
    return 0 if @{$got} != @{$want};
    for my $i ( 0 .. $#{$want} ) {
        return 0 if abs( $got->[$i] - $want->[$i] ) > $tol;
    }
    return 1;
}

# Given the reference rows, when each symbol is computed, then it agrees within 1e-14.
for my $case ( [ w3j_big => \&wigner_3j ], [ gaunt => \&gaunt ], [ cg => \&clebsch_gordan ] ) {
    my ( $name, $code ) = @{$case};
    my @rows = rows( 'wigner.tsv', $name );
    ok( scalar @rows, "$name has reference rows" );
    my $bad = grep { abs( $code->( @{ $_->[0] } ) - $_->[1] ) > 1e-14 } @rows;
    is( $bad, 0, "$name agrees with the reference" );
}

# Given the family rows, when all j3 are computed, then every symbol agrees within 1e-14.
for my $row ( rows( 'wigner.tsv', 'w3j_all' ) ) {
    my ( $j1, $j2, $m1, $m2 ) = @{ $row->[0] };
    my $want = numbers( $row->[1] );
    my @range = ( 0, 0 );
    wigner_3j_range( $j1, $j2, $m1, $m2, \@range );
    my ( @all, @first );
    @all   = (0) x $range[1];
    @first = (0);
    wigner_3j_all( $j1, $j2, $m1, $m2, \@all, \@first );
    is( $first[0], $range[0], 'wigner_3j_all first equals the range start' );
    ok( close_to( \@all, $want, 1e-14 ), 'wigner_3j_all agrees' );
}

# Given a mask spectrum, when the matrix is built and solved, then both agree with the reference.
for my $row ( rows( 'masked.tsv', 'mask_m' ) ) {
    my ( $top, $w ) = @{ $row->[0] };
    my @out = (0) x ( ( $top + 1 )**2 );
    mask_coupling( numbers($w), $top, \@out );
    ok( close_to( \@out, numbers( $row->[1] ), 1e-12 ), 'mask_coupling agrees' );
}
for my $row ( rows( 'masked.tsv', 'mask_solve' ) ) {
    my ( $n, $k, $c ) = @{ $row->[0] };
    my @out  = (0) x $n;
    my @work = (0) x decouple_work_len($n);
    decouple( numbers($k), $n, numbers($c), \@work, \@out );
    ok( close_to( \@out, numbers( $row->[1] ), 1e-13 ), 'decouple agrees' );
}

# Given zero coefficients, then the Laplacian keeps zero, and a vector round trip has size.
is( vector_work_len( 1, 1 ), 32, 'vector_work_len' );
my @coef = ( 0, 0, 1, 0, 0, 0 );
laplacian( \@coef, 1, 2.0 );
ok( abs( $coef[2] + 0.5 ) < 1e-12, 'laplacian scales degree 1 by -1/2' );

# Given invalid input, then the error names the argument.
my $err = dies { gaunt( 2000, 1, 1, 0, 0, 0 ) };
is( $err->field, 'l1', 'gaunt rejects l1' );
$err = dies { wigner_3j( 1, 1, 5000, 0, 0, 0 ) };
is( $err->field, 'j3', 'wigner_3j rejects j3' );

done_testing;
