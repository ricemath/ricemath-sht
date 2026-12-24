package main;
use strict;
use warnings;
use Carp           qw(croak);
use Cwd            qw(getcwd);
use English        qw(-no_match_vars);
use File::Basename qw(dirname);
use File::Copy     qw(copy);
use File::Find;
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use Test2::V0;

# Run from the repository root (prove perl/t) or from perl/ (prove t).
my $base = -e 'perl/MANIFEST' ? 'perl/' : q{};

my $have_make = grep { -x File::Spec->catfile( $_, 'make' ) } File::Spec->path;
skip_all('make is not installed') if !$have_make;

# The copy lives outside the tree, so the run leaves no file in the repository.
my $tmp = tempdir( CLEANUP => 1 );
my $src = File::Spec->rel2abs( $base || q{.} );
my $dst = File::Spec->catdir( $tmp, 'perl' );

my @files;
find( { no_chdir => 1, wanted => sub { push @files, $File::Find::name if -f } }, $src );
for my $f (@files) {
    my $rel = File::Spec->abs2rel( $f, $src );
    my $to  = File::Spec->catfile( $dst, $rel );
    make_path( dirname($to) );
    copy( $f, $to ) or croak "copy $rel: $OS_ERROR";
}

my $here = getcwd();
chdir $dst or croak "chdir: $OS_ERROR";
for my $cmd ( [ $EXECUTABLE_NAME, 'Makefile.PL' ], [ 'make', 'distcheck' ], [ 'make', 'dist' ] ) {
    my $pid = open my $out, '-|' // croak "fork: $OS_ERROR";
    if ( !$pid ) {
        open STDERR, '>&', \*STDOUT or croak "dup: $OS_ERROR";
        exec @{$cmd} or croak "exec: $OS_ERROR";
    }
    my $text = do { local $INPUT_RECORD_SEPARATOR = undef; <$out> };
    close $out;
    is( $CHILD_ERROR, 0, "@{$cmd} works" ) or diag($text);
    if ( $cmd->[-1] eq 'distcheck' ) {
        unlike(
            $text,
            qr/^Not[ ]in[ ]MANIFEST|^No[ ]such[ ]file/mx,
            'distcheck finds no missing file'
        );
    }
}
my @tarball = glob 'Math-RiceMath-Sht-*.tar.gz';
is( scalar @tarball, 1, 'make dist writes one tarball' );
chdir $here or croak "chdir: $OS_ERROR";

done_testing;

1;
