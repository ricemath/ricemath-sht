package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;

# Run from the repository root (prove perl/t) or from perl/ (prove t).
my $base = -e 'perl/MANIFEST' ? 'perl/' : q{};
my $root = $base              ? q{}     : '../';

my %manifest;
open my $mh, '<', "${base}MANIFEST" or croak "MANIFEST: $!";
while ( my $line = <$mh> ) {
    chomp $line;
    $line =~ s/\s.*//x;
    $manifest{$line} = 1 if length $line;
}
close $mh;

my @files;
find( { no_chdir => 1, wanted => sub { push @files, $File::Find::name if -f } }, "${base}." );
for my $f ( sort @files ) {
    ( my $rel = $f ) =~ s{^\Q$base\E(\./)?}{}x;
    next if $rel =~ m{^(?:blib/|pm_to_blib|Makefile$|MYMETA)}x;
    ok( $manifest{$rel}, "$rel is in MANIFEST" );
}
for my $m ( sort keys %manifest ) {
    ok( -e "$base$m", "$m exists" );
}

open my $ch, '<', "${root}Cargo.toml" or croak "Cargo.toml: $!";
my $cargo;
while (<$ch>) {
    if (/^version\s*=\s*"([^"]+)"/x) { $cargo = $1; last }
}
close $ch;

require Math::RiceMath::Sht;
is( $Math::RiceMath::Sht::VERSION, $cargo, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Sht->can('import'), 'module loads' );

done_testing;

1;
