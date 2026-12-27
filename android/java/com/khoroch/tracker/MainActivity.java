package com.khoroch.tracker;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.ContentValues;
import android.graphics.Color;
import android.graphics.Insets;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.provider.MediaStore;
import android.text.InputType;
import android.util.TypedValue;
import android.view.DisplayCutout;
import android.view.HapticFeedbackConstants;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.widget.FrameLayout;

import java.io.OutputStream;
import java.nio.charset.StandardCharsets;

public class MainActivity extends NativeActivity {
    static {
        System.loadLibrary("khoroch");
    }

    private static native void nativeOnTextResult(String tag, String value);
    private static native void nativeOnExportStatus(String msg);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Window w = getWindow();
        if (w != null) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                WindowManager.LayoutParams lp = w.getAttributes();
                lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
                w.setAttributes(lp);
            }
            w.setStatusBarColor(Color.TRANSPARENT);
            w.setNavigationBarColor(Color.TRANSPARENT);
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                w.setDecorFitsSystemWindows(false);
            } else {
                w.getDecorView().setSystemUiVisibility(
                        View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                                | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                );
            }
            setSystemBarAppearance(true);
        }
    }

    public int[] getSafeInsets() {
        int[] out = new int[]{0, 0, 0, 0};
        try {
            WindowInsets wi = getWindow().getDecorView().getRootWindowInsets();
            if (wi != null) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    Insets sys = wi.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                    out[0] = sys.top;
                    out[1] = sys.bottom;
                    out[2] = sys.left;
                    out[3] = sys.right;
                } else {
                    out[0] = wi.getSystemWindowInsetTop();
                    out[1] = wi.getSystemWindowInsetBottom();
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                        DisplayCutout dc = wi.getDisplayCutout();
                        if (dc != null) out[0] = Math.max(out[0], dc.getSafeInsetTop());
                    }
                }
            }
        } catch (Throwable ignored) {}
        return out;
    }

    public void performHaptic(final int kind) {
        runOnUiThread(() -> {
            try {
                View v = getWindow().getDecorView();
                int code = HapticFeedbackConstants.CLOCK_TICK;
                if (kind == 2) code = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R
                        ? HapticFeedbackConstants.CONFIRM
                        : HapticFeedbackConstants.VIRTUAL_KEY;
                else if (kind == 3) code = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R
                        ? HapticFeedbackConstants.REJECT
                        : HapticFeedbackConstants.LONG_PRESS;
                v.performHapticFeedback(code, HapticFeedbackConstants.FLAG_IGNORE_VIEW_SETTING);
            } catch (Throwable ignored) {}
        });
    }

    public void setSystemBarAppearance(final boolean darkTheme) {
        runOnUiThread(() -> {
            try {
                Window w = getWindow();
                int flags = w.getDecorView().getSystemUiVisibility();
                if (darkTheme) {
                    flags &= ~View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) flags &= ~View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                } else {
                    flags |= View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) flags |= View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                }
                w.getDecorView().setSystemUiVisibility(flags);
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    WindowInsetsController ctrl = w.getInsetsController();
                    if (ctrl != null) {
                        int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                                | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                        ctrl.setSystemBarsAppearance(darkTheme ? 0 : mask, mask);
                    }
                }
            } catch (Throwable ignored) {}
        });
    }

    public String getFilesDirPath() {
        return getFilesDir().getAbsolutePath();
    }

    public void showTextInput(final String tag, final String title, final String initial, final String hint, final boolean darkTheme) {
        runOnUiThread(() -> {
            int themeRes = darkTheme
                    ? android.R.style.Theme_DeviceDefault_Dialog_Alert
                    : android.R.style.Theme_DeviceDefault_Light_Dialog_Alert;

            final EditText et = new EditText(MainActivity.this);
            et.setText(initial != null ? initial : "");
            et.setHint(hint != null ? hint : "");
            et.setSingleLine(true);
            et.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
            et.setTextColor(darkTheme ? Color.WHITE : Color.rgb(17, 24, 39));
            et.setHintTextColor(darkTheme ? Color.rgb(120, 134, 150) : Color.rgb(140, 150, 164));
            et.setSelection(et.getText().length());

            GradientDrawable bg = new GradientDrawable();
            bg.setColor(darkTheme ? Color.rgb(22, 30, 39) : Color.rgb(245, 246, 248));
            bg.setCornerRadius(dp(10));
            bg.setStroke(dp(1), darkTheme ? Color.rgb(52, 211, 153) : Color.rgb(13, 148, 108));
            et.setBackground(bg);
            et.setPadding(dp(14), dp(12), dp(14), dp(12));

            FrameLayout box = new FrameLayout(MainActivity.this);
            FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(
                    FrameLayout.LayoutParams.MATCH_PARENT,
                    FrameLayout.LayoutParams.WRAP_CONTENT
            );
            lp.setMargins(dp(20), dp(12), dp(20), dp(4));
            et.setLayoutParams(lp);
            box.addView(et);

            AlertDialog dlg = new AlertDialog.Builder(MainActivity.this, themeRes)
                    .setTitle(title)
                    .setView(box)
                    .setPositiveButton("ঠিক আছে", (d, which) -> {
                        try { nativeOnTextResult(tag, et.getText().toString()); } catch (Throwable ignored) {}
                    })
                    .setNegativeButton("বাতিল", null)
                    .create();

            if (dlg.getWindow() != null) {
                dlg.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE);
            }
            dlg.setOnShowListener(di -> {
                et.requestFocus();
                et.postDelayed(() -> {
                    InputMethodManager imm = (InputMethodManager) getSystemService(INPUT_METHOD_SERVICE);
                    if (imm != null) imm.showSoftInput(et, InputMethodManager.SHOW_IMPLICIT);
                }, 120);
            });
            dlg.show();
        });
    }

    public void shareAndSaveText(final String filename, final String mime, final String content) {
        new Thread(() -> {
            String status = "Saved: Downloads/Khoroch/" + filename;
            try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    ContentValues cv = new ContentValues();
                    cv.put(MediaStore.Downloads.DISPLAY_NAME, filename);
                    cv.put(MediaStore.Downloads.MIME_TYPE, mime);
                    cv.put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/Khoroch");
                    Uri uri = getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, cv);
                    if (uri != null) {
                        try (OutputStream os = getContentResolver().openOutputStream(uri)) {
                            if (os != null) os.write(content.getBytes(StandardCharsets.UTF_8));
                        }
                    }
                } else {
                    java.io.File dir = new java.io.File(getExternalFilesDir(null), "Khoroch");
                    dir.mkdirs();
                    java.io.File f = new java.io.File(dir, filename);
                    try (java.io.FileOutputStream fos = new java.io.FileOutputStream(f)) {
                        fos.write(content.getBytes(StandardCharsets.UTF_8));
                    }
                }
            } catch (Throwable e) {
                status = "Export error: " + e.getMessage();
            }
            final String msg = status;
            runOnUiThread(() -> {
                try { nativeOnExportStatus(msg); } catch (Throwable ignored) {}
            });
        }).start();
    }

    private int dp(int v) {
        return (int) TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics());
    }
}
