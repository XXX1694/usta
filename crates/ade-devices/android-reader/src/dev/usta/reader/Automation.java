package dev.usta.reader;

import android.app.UiAutomation;
import android.graphics.Point;
import android.os.Build;
import android.os.HandlerThread;
import android.os.Looper;
import android.os.SystemClock;
import android.view.Display;
import android.view.accessibility.AccessibilityNodeInfo;
import java.lang.reflect.Constructor;
import java.lang.reflect.Method;

final class Automation {
  private static final int BESIDE_OTHER_SERVICES = 1;
  private static final long ROOT_PATIENCE = 500;
  private static final long ROOT_PAUSE = 20;

  private final HandlerThread thread = new HandlerThread("usta-reader");
  private UiAutomation open;

  Automation() {
    thread.setDaemon(true);
    thread.start();
  }

  Looper looper() {
    return thread.getLooper();
  }

  void connect() throws Exception {
    if (open != null) {
      return;
    }
    Class<?> kind = Class.forName("android.app.UiAutomationConnection");
    Constructor<?> connection = kind.getDeclaredConstructor();
    connection.setAccessible(true);
    UiAutomation automation = null;
    for (Constructor<?> way : UiAutomation.class.getDeclaredConstructors()) {
      Class<?>[] wants = way.getParameterTypes();
      if (wants.length == 2 && wants[0] == Looper.class) {
        way.setAccessible(true);
        automation = (UiAutomation) way.newInstance(looper(), connection.newInstance());
      }
    }
    if (automation == null) {
      throw new IllegalStateException("this Android opens no UiAutomation");
    }
    Method connect = UiAutomation.class.getDeclaredMethod("connect", int.class);
    connect.setAccessible(true);
    connect.invoke(automation, BESIDE_OTHER_SERVICES);
    open = automation;
  }

  void disconnect() {
    UiAutomation leaving = open;
    open = null;
    if (leaving == null) {
      return;
    }
    try {
      Method disconnect = UiAutomation.class.getDeclaredMethod("disconnect");
      disconnect.setAccessible(true);
      disconnect.invoke(leaving);
    } catch (Exception ignored) {
      System.exit(0);
    }
  }

  AccessibilityNodeInfo root() throws Exception {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE || !open.clearCache()) {
      throw new Unfit("Android " + Build.VERSION.RELEASE + " keeps old elements");
    }
    long until = SystemClock.uptimeMillis() + ROOT_PATIENCE;
    while (true) {
      AccessibilityNodeInfo root = open.getRootInActiveWindow();
      if (root != null || SystemClock.uptimeMillis() >= until) {
        return root;
      }
      Thread.sleep(ROOT_PAUSE);
    }
  }

  static Display display() throws Exception {
    Class<?> kind = Class.forName("android.hardware.display.DisplayManagerGlobal");
    Object displays = kind.getMethod("getInstance").invoke(null);
    Method real = kind.getMethod("getRealDisplay", int.class);
    return (Display) real.invoke(displays, Display.DEFAULT_DISPLAY);
  }

  static Point sizeOf(Display display) {
    Point size = new Point();
    display.getRealSize(size);
    return size;
  }
}
