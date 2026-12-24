package main;
use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use Test2::V0;

# Run from the repository root (prove perl/t) or from perl/ (prove t).
my $base = -e 'perl/MANIFEST' ? 'perl/' : q{};
my $root = $base              ? q{}     : '../';

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $OS_ERROR";
    return $text;
}

my $doc    = slurp("${root}docs/perl.md");
my $script = slurp("${base}examples/example.pl");

my $marker = '<!-- expected output of perl/examples/example.pl -->';
my $pos    = index $doc, $marker;
ok( $pos >= 0, 'the document has the marker' ) or bail_out('no marker');

my $before  = substr $doc, 0, $pos;
my $after   = substr $doc, $pos + length $marker;
my ($block) = $after =~ m{\A\s*```text\n(.*?)```}sx;
ok( defined $block, 'a text block follows the marker' ) or bail_out('no text block');

# The last perl block before the marker must be the script.
my @perl_block = $before =~ m{```perl\n(.*?)```}sgx;
is( $perl_block[-1], $script, 'the perl block equals perl/examples/example.pl' );

# Run the example with the same Perl and the same library path.
open my $pipe, '-|', $EXECUTABLE_NAME, "-I${base}lib", "${base}examples/example.pl"
    or croak "run: $OS_ERROR";
my $output = do { local $INPUT_RECORD_SEPARATOR = undef; <$pipe> };
close $pipe;
is( $CHILD_ERROR, 0, 'the example exits with 0' );

my @want = split /\n/x, $block;
my @got  = split /\n/x, $output;
for my $i ( 0 .. ( @want > @got ? $#want : $#got ) ) {
    my $w = $want[$i] // '(no line)';
    my $g = $got[$i]  // '(no line)';
    is( $g, $w, 'output line ' . ( $i + 1 ) . " equals the document: $w" );
}

# The document names every exported name.
require Math::RiceMath::Sht;
my @export = @Math::RiceMath::Sht::EXPORT_OK;
ok( scalar @export, 'the module has exports' );
for my $name ( sort @export ) {
    ( my $base_name = $name ) =~ s/_f32\z//x;
    ok( index( $doc, "`$name`" ) >= 0 || index( $doc, "`${base_name}_f32`" ) >= 0,
        "the document names $name" );
}

done_testing;

1;
