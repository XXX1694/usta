package dev.usta.reader;

import android.os.Build;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.InputEvent;
import android.view.MotionEvent;
import java.lang.reflect.Method;

final class Finger {
  private static final int DO_NOT_WAIT = 0;
  private static final int UNTIL_HANDLED = 2;
  private static final long STEP = 10;
  private static final long LONGEST_TOUCHDOWN = 3_000;
  private static final long LONGEST_REST = 250;

  private final Object input;
  private final Method inject;

  Finger() throws Exception {
    Class<?> kind;
    try {
      kind = Class.forName("android.hardware.input.InputManagerGlobal");
    } catch (ClassNotFoundException older) {
      kind = Class.forName("android.hardware.input.InputManager");
    }
    try {
      input = kind.getMethod("getInstance").invoke(null);
      inject = kind.getMethod("injectInputEvent", InputEvent.class, int.class);
    } catch (NoSuchMethodException trouble) {
      throw new Unfit("Android " + Build.VERSION.RELEASE + " lends no finger");
    }
  }

  String swipe(float fromX, float fromY, float toX, float toY, long takes) throws Exception {
    long down = SystemClock.uptimeMillis();
    boolean isTaken = send(MotionEvent.ACTION_DOWN, down, fromX, fromY, UNTIL_HANDLED);
    long begun = SystemClock.uptimeMillis();
    if (!isTaken || begun - down > LONGEST_TOUCHDOWN) {
      return takenBack(down, fromX, fromY);
    }
    int steps = Math.max(2, (int) (takes / STEP));
    for (int step = 1; step <= steps; step++) {
      long due = begun + takes * step / steps;
      SystemClock.sleep(Math.max(0, due - SystemClock.uptimeMillis()));
      if (step == 1 && SystemClock.uptimeMillis() - begun > LONGEST_REST) {
        return takenBack(down, fromX, fromY);
      }
      float share = step / (float) steps;
      float x = fromX + (toX - fromX) * share;
      float y = fromY + (toY - fromY) * share;
      send(MotionEvent.ACTION_MOVE, down, x, y, DO_NOT_WAIT);
    }
    boolean isLifted = send(MotionEvent.ACTION_UP, down, toX, toY, UNTIL_HANDLED);
    return isLifted ? "swiped" : "lost the lift of the finger";
  }

  private String takenBack(long down, float x, float y) throws Exception {
    send(MotionEvent.ACTION_CANCEL, down, x, y, DO_NOT_WAIT);
    return "slow " + (SystemClock.uptimeMillis() - down);
  }

  private boolean send(int action, long down, float x, float y, int waits) throws Exception {
    long now = SystemClock.uptimeMillis();
    float pressure = action == MotionEvent.ACTION_UP ? 0f : 1f;
    MotionEvent event = MotionEvent.obtain(down, now, action, x, y, pressure, 1f, 0, 1f, 1f, 0, 0);
    event.setSource(InputDevice.SOURCE_TOUCHSCREEN);
    try {
      return (Boolean) inject.invoke(input, event, waits);
    } finally {
      event.recycle();
    }
  }
}
