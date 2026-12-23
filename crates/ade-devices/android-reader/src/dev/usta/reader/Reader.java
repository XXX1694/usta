package dev.usta.reader;

import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.Display;
import android.view.accessibility.AccessibilityNodeInfo;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.FileDescriptor;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.InvocationTargetException;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ExecutionException;

public final class Reader {
  private static final String READ = "read";
  private static final String REST = "rest";
  private static final String SWIPE = "swipe";
  private static final long STAYS = 2_000;
  private static final long STAYS_WITH_THE_WEB = 20_000;

  private final Automation automation = new Automation();
  private final Handler clock = new Handler(automation.looper());
  private final Runnable leaving = this::letGo;
  private long stays = STAYS;
  private Finger finger;

  public static void main(String[] words) throws Exception {
    PrintStream said =
        new PrintStream(new FileOutputStream(FileDescriptor.out), false, "UTF-8");
    System.setOut(System.err);
    String itself = System.getenv("CLASSPATH");
    if (itself != null) {
      new File(itself).delete();
    }
    Looper.prepareMainLooper();
    Reader reader = new Reader();
    tell(said, reader.begun());
    BufferedReader asked =
        new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
    for (String line = asked.readLine(); line != null; line = asked.readLine()) {
      tell(said, reader.answer(line.trim()));
    }
    reader.letGo();
    System.exit(0);
  }

  private static void tell(PrintStream said, String line) {
    said.print(line);
    said.print('\n');
    said.flush();
  }

  private String answer(String asked) {
    String[] words = asked.split(" ");
    switch (words[0]) {
      case READ:
        return page();
      case REST:
        letGo();
        return "resting";
      case SWIPE:
        return swiped(words);
      default:
        return "lost the question " + asked;
    }
  }

  private synchronized String begun() {
    try {
      automation.connect();
      automation.root();
      clock.postDelayed(leaving, stays);
      return "ready";
    } catch (Exception trouble) {
      return told(trouble);
    }
  }

  private synchronized String page() {
    clock.removeCallbacks(leaving);
    try {
      long begun = SystemClock.uptimeMillis();
      automation.connect();
      AccessibilityNodeInfo root = automation.root();
      if (root == null) {
        return "lost no window is in front";
      }
      Display display = Automation.display();
      Page page = new Page(root, display.getRotation(), Automation.sizeOf(display));
      stays = page.showsTheWeb() ? STAYS_WITH_THE_WEB : STAYS;
      return "page " + (SystemClock.uptimeMillis() - begun) + " " + page;
    } catch (Exception trouble) {
      return told(trouble);
    } finally {
      clock.postDelayed(leaving, stays);
    }
  }

  private String swiped(String[] words) {
    try {
      if (finger == null) {
        finger = new Finger();
      }
      return finger.swipe(
          Float.parseFloat(words[1]),
          Float.parseFloat(words[2]),
          Float.parseFloat(words[3]),
          Float.parseFloat(words[4]),
          Long.parseLong(words[5]));
    } catch (Exception trouble) {
      return told(trouble);
    }
  }

  private synchronized void letGo() {
    clock.removeCallbacks(leaving);
    automation.disconnect();
  }

  private static String told(Throwable trouble) {
    Throwable cause = trouble;
    while (isWrapped(cause) && cause.getCause() != null) {
      cause = cause.getCause();
    }
    String kind = cause instanceof Unfit ? "unfit " : "lost ";
    return kind + String.valueOf(cause.getMessage()).replace('\n', ' ');
  }

  private static boolean isWrapped(Throwable trouble) {
    return trouble instanceof InvocationTargetException || trouble instanceof ExecutionException;
  }
}
