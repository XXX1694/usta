package dev.usta.reader;

import android.graphics.Point;
import android.graphics.Rect;
import android.view.accessibility.AccessibilityNodeInfo;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

final class Page {
  private static final int DEEPEST = 256;
  private static final char INSTEAD = '.';
  private static final int AT_ONCE = 4;
  private static final int AHEAD = AccessibilityNodeInfo.FLAG_PREFETCH_DESCENDANTS_DEPTH_FIRST;
  private static final String WEB = "android.webkit.WebView";
  private static final ExecutorService HANDS = Executors.newFixedThreadPool(AT_ONCE);

  private final StringBuilder written = new StringBuilder(64 * 1024);
  private final Rect screen;
  private final Rect bounds = new Rect();
  private boolean showsTheWeb;

  Page(AccessibilityNodeInfo root, int rotation, Point size) throws Exception {
    screen = new Rect(0, 0, size.x, size.y);
    written.append("<hierarchy rotation=\"").append(rotation).append("\">");
    node(root, 0);
    written.append("</hierarchy>");
  }

  boolean showsTheWeb() {
    return showsTheWeb;
  }

  @Override
  public String toString() {
    return written.toString();
  }

  private void node(AccessibilityNodeInfo node, int depth) throws Exception {
    showsTheWeb |= WEB.contentEquals(String.valueOf(node.getClassName()));
    written.append("<node");
    said("text", node.getText());
    said("resource-id", node.getViewIdResourceName());
    said("class", node.getClassName());
    said("content-desc", node.getContentDescription());
    flag("clickable", node.isClickable());
    flag("checked", node.isChecked());
    flag("selected", node.isSelected());
    flag("focused", node.isFocused());
    flag("password", node.isPassword());
    if (!node.isEnabled()) {
      written.append(" enabled=\"false\"");
    }
    node.getBoundsInScreen(bounds);
    if (!bounds.intersect(screen)) {
      bounds.setEmpty();
    }
    written.append(" bounds=\"").append(bounds.toShortString()).append("\">");
    if (depth < DEEPEST) {
      for (Future<AccessibilityNodeInfo> asked : children(node)) {
        AccessibilityNodeInfo child = asked.get();
        if (child != null && child.isVisibleToUser()) {
          node(child, depth + 1);
        }
      }
    }
    written.append("</node>");
  }

  private static List<Future<AccessibilityNodeInfo>> children(AccessibilityNodeInfo node) {
    List<Future<AccessibilityNodeInfo>> children = new ArrayList<>();
    for (int at = 0; at < node.getChildCount(); at++) {
      int one = at;
      children.add(HANDS.submit(() -> node.getChild(one, AHEAD)));
    }
    return children;
  }

  private void flag(String name, boolean raised) {
    if (raised) {
      written.append(' ').append(name).append("=\"true\"");
    }
  }

  private void said(String name, CharSequence words) {
    if (words == null || words.length() == 0) {
      return;
    }
    written.append(' ').append(name).append("=\"");
    String text = words.toString();
    for (int at = 0; at < text.length(); ) {
      int letter = text.codePointAt(at);
      at += Character.charCount(letter);
      letter(letter);
    }
    written.append('"');
  }

  private void letter(int letter) {
    switch (letter) {
      case '&':
        written.append("&amp;");
        break;
      case '<':
        written.append("&lt;");
        break;
      case '>':
        written.append("&gt;");
        break;
      case '"':
        written.append("&quot;");
        break;
      case '\t':
      case '\n':
      case '\r':
        written.append("&#").append(letter).append(';');
        break;
      default:
        written.appendCodePoint(isWritable(letter) ? letter : INSTEAD);
    }
  }

  private static boolean isWritable(int letter) {
    return letter >= 0x20 && letter <= 0xD7FF
        || letter >= 0xE000 && letter <= 0xFFFD
        || letter >= 0x10000;
  }
}
