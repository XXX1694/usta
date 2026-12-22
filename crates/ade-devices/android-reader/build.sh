#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
sdk=${ANDROID_HOME:-$HOME/Library/Android/sdk}
jdk=${JAVA_HOME:-/Applications/Android Studio.app/Contents/jbr/Contents/Home}
api=35
tools=35.0.1
android="$sdk/platforms/android-$api/android.jar"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
mkdir "$work/classes"
find "$here/src" -name '*.java' | LC_ALL=C sort > "$work/sources"
"$jdk/bin/javac" -nowarn -g:none -encoding UTF-8 -source 11 -target 11 \
  -classpath "$android" -d "$work/classes" @"$work/sources"
find "$work/classes" -name '*.class' | LC_ALL=C sort > "$work/built"
JAVA_HOME="$jdk" "$sdk/build-tools/$tools/d8" --release --min-api 26 --lib "$android" \
  --output "$work" @"$work/built"
cp "$work/classes.dex" "$here/reader.dex"
cd "$here"
{ find src -name '*.java' | LC_ALL=C sort; echo reader.dex; } | xargs shasum -a 256 > SHA256SUMS
ls -l reader.dex
