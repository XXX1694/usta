package dev.usta.reader;

final class Unfit extends Exception {
  Unfit(String why) {
    super(why);
  }
}
