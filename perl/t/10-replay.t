package main;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Replay;

# Replay of the fixture results of the Rust core through the public subs.
my $path = $ENV{RICEMATH_SHT_RESULTS};
die "RICEMATH_SHT_RESULTS is not set: run tools/gate.sh or set it to the fixture results file\n"
    if !defined $path || !length $path;

my $file = Replay::read_results($path);
my @rows = @{ $file->{rows} };

is( scalar @rows, $file->{end}, 'the R count equals the END count' );

my %seen = map { $_->{name} => 1 } @rows;
is( [ sort keys %seen ], [ Replay::functions() ], 'every function has a line' );

my ( @diff, $same );
for my $row (@rows) {
    my $got = Replay::replay_row($row);
    my @bad = grep { $got->{$_} ne $row->{$_} } qw(status results detail);
    if (@bad) {
        push @diff,
            "$row->{case}: @bad want $row->{status} $row->{detail} got $got->{status} $got->{detail}";
    }
    else { $same++ }
}
note( 'replayed ' . scalar(@rows) . " lines, $same equal, " . scalar(@diff) . ' different' );
note($_) for @diff[ 0 .. ( $#diff < 9 ? $#diff : 9 ) ];
is( \@diff, [], 'every R line has the same status, bits and detail field' );

is( Replay::double_to_bits( Replay::bits_to_double('3ff8000000000000') ),
    '3ff8000000000000', 'double bits round trip' );
is( Replay::float_to_bits( Replay::bits_to_float('3fc00000') ),
    '3fc00000', 'float bits round trip' );

done_testing;

1;
