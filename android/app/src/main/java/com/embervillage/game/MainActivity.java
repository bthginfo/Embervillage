package com.embervillage.game;

import android.content.Context;
import android.hardware.input.InputManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.os.VibratorManager;
import android.view.Display;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;

import com.google.androidgamesdk.GameActivity;

/**
 * Embervillage host activity.
 *
 * Bevy's gamepad backend (gilrs) has no Android implementation, so this activity intercepts
 * gamepad/joystick input before GameActivity sees it and forwards it to Rust through a tiny JNI
 * bridge (see src/platform/android.rs). Rust turns it into regular Bevy gamepad events.
 */
public class MainActivity extends GameActivity implements InputManager.InputDeviceListener {
    static {
        System.loadLibrary("embervillage");
    }

    // Order must match AXIS_* indices in src/platform/android.rs
    private static final int[] AXES = {
            MotionEvent.AXIS_X, MotionEvent.AXIS_Y,
            MotionEvent.AXIS_Z, MotionEvent.AXIS_RZ,
            MotionEvent.AXIS_RX, MotionEvent.AXIS_RY,
            MotionEvent.AXIS_HAT_X, MotionEvent.AXIS_HAT_Y,
            MotionEvent.AXIS_LTRIGGER, MotionEvent.AXIS_RTRIGGER,
            MotionEvent.AXIS_BRAKE, MotionEvent.AXIS_GAS,
    };

    private static native void nativeKey(int deviceId, int keyCode, boolean down);

    private static native void nativeMotion(int deviceId, float x, float y, float z, float rz,
                                            float rx, float ry, float hatX, float hatY,
                                            float lt, float rt, float brake, float gas);

    private static native void nativeDeviceRemoved(int deviceId);

    private static native void nativeSystemBack();

    /** Returns (durationMs << 16) | amplitude(0..255), or 0 if no rumble is pending. */
    private static native long nativePollRumble();

    private final Handler handler = new Handler(Looper.getMainLooper());
    private int lastPadDevice = -1;

    private final Runnable rumblePoller = new Runnable() {
        @Override
        public void run() {
            try {
                long req = nativePollRumble();
                if (req != 0) {
                    int amp = (int) (req & 0xFFFF);
                    long ms = req >> 16;
                    rumble(ms, Math.max(1, Math.min(255, amp)));
                }
            } catch (Throwable ignored) {
            }
            handler.postDelayed(this, 33);
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        InputManager im = (InputManager) getSystemService(Context.INPUT_SERVICE);
        if (im != null) {
            im.registerInputDeviceListener(this, handler);
        }
        hideSystemUi();
        lockRefreshRate();
    }

    /**
     * Ask for a steady 60 Hz. On a 90 or 120 Hz screen a game that cannot hold that rate is shown some frames for
     * one refresh and some for two, which reads as a stutter however fast it runs; at 60 every frame is shown alike.
     */
    private void lockRefreshRate() {
        try {
            Display d = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R ? getDisplay() : getWindowManager().getDefaultDisplay();
            if (d == null) {
                return;
            }
            Display.Mode cur = d.getMode();
            Display.Mode best = null;
            for (Display.Mode m : d.getSupportedModes()) {
                if (m.getPhysicalWidth() == cur.getPhysicalWidth() && m.getPhysicalHeight() == cur.getPhysicalHeight()
                        && Math.abs(m.getRefreshRate() - 60f) < 1.5f) {
                    best = m;
                }
            }
            WindowManager.LayoutParams lp = getWindow().getAttributes();
            if (best != null) {
                lp.preferredDisplayModeId = best.getModeId();
            }
            lp.preferredRefreshRate = 60f;
            getWindow().setAttributes(lp);
        } catch (Throwable ignored) {
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        hideSystemUi();
        lockRefreshRate();
        handler.removeCallbacks(rumblePoller);
        handler.postDelayed(rumblePoller, 33);
    }

    @Override
    protected void onPause() {
        handler.removeCallbacks(rumblePoller);
        super.onPause();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemUi();
        }
    }

    private void hideSystemUi() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            WindowInsetsController c = getWindow().getInsetsController();
            if (c != null) {
                c.hide(WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars());
                c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        }
        View decorView = getWindow().getDecorView();
        decorView.setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_FULLSCREEN);
    }

    private static boolean isGamepadSource(int source) {
        return (source & InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD
                || (source & InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
                || (source & InputDevice.SOURCE_DPAD) == InputDevice.SOURCE_DPAD;
    }

    private static boolean isPadKey(int keyCode) {
        return KeyEvent.isGamepadButton(keyCode)
                || keyCode == KeyEvent.KEYCODE_DPAD_UP || keyCode == KeyEvent.KEYCODE_DPAD_DOWN
                || keyCode == KeyEvent.KEYCODE_DPAD_LEFT || keyCode == KeyEvent.KEYCODE_DPAD_RIGHT
                || keyCode == KeyEvent.KEYCODE_DPAD_CENTER;
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        int code = event.getKeyCode();
        int source = event.getSource();
        InputDevice dev = event.getDevice();
        boolean fromPad = isGamepadSource(source) || (dev != null && isGamepadSource(dev.getSources()));
        if (fromPad && (isPadKey(code) || code == KeyEvent.KEYCODE_BACK || code == KeyEvent.KEYCODE_MENU
                || code == KeyEvent.KEYCODE_MEDIA_RECORD)) {
            lastPadDevice = event.getDeviceId();
            int action = event.getAction();
            try {
                if (action == KeyEvent.ACTION_DOWN && event.getRepeatCount() == 0) {
                    nativeKey(event.getDeviceId(), code, true);
                } else if (action == KeyEvent.ACTION_UP) {
                    nativeKey(event.getDeviceId(), code, false);
                }
            } catch (Throwable ignored) {
            }
            // Consume: prevents Android from turning B into BACK and avoids double input.
            return true;
        }
        if (code == KeyEvent.KEYCODE_BACK) {
            // Touch back gesture / nav button: let the game handle it (opens/closes menus).
            if (event.getAction() == KeyEvent.ACTION_UP) {
                try {
                    nativeSystemBack();
                } catch (Throwable ignored) {
                }
            }
            return true;
        }
        return super.dispatchKeyEvent(event);
    }

    @Override
    public boolean dispatchGenericMotionEvent(MotionEvent event) {
        int source = event.getSource();
        if ((source & InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
                && event.getAction() == MotionEvent.ACTION_MOVE) {
            lastPadDevice = event.getDeviceId();
            float[] v = new float[AXES.length];
            for (int i = 0; i < AXES.length; i++) {
                v[i] = event.getAxisValue(AXES[i]);
            }
            try {
                nativeMotion(event.getDeviceId(), v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7],
                        v[8], v[9], v[10], v[11]);
            } catch (Throwable ignored) {
            }
            return true;
        }
        return super.dispatchGenericMotionEvent(event);
    }

    private void rumble(long ms, int amplitude) {
        InputDevice dev = lastPadDevice < 0 ? null : InputDevice.getDevice(lastPadDevice);
        if (dev == null) {
            // no controller: on the phone build the phone itself gives a short, soft knock
            if (getPackageName().endsWith(".phone")) {
                try {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                        VibratorManager vm = (VibratorManager) getSystemService(VIBRATOR_MANAGER_SERVICE);
                        Vibrator v = vm == null ? null : vm.getDefaultVibrator();
                        if (v != null && v.hasVibrator()) {
                            v.vibrate(VibrationEffect.createOneShot(Math.max(12, ms / 2), Math.max(1, Math.min(255, amplitude / 2))));
                        }
                    }
                } catch (Throwable ignored) {
                }
            }
            return;
        }
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                VibratorManager vm = dev.getVibratorManager();
                int[] ids = vm.getVibratorIds();
                if (ids.length == 0) {
                    return;
                }
                for (int id : ids) {
                    Vibrator v = vm.getVibrator(id);
                    if (v != null && v.hasVibrator()) {
                        v.vibrate(VibrationEffect.createOneShot(ms, amplitude));
                    }
                }
            } else {
                Vibrator v = dev.getVibrator();
                if (v != null && v.hasVibrator()) {
                    v.vibrate(VibrationEffect.createOneShot(ms, amplitude));
                }
            }
        } catch (Throwable ignored) {
        }
    }

    @Override
    public void onInputDeviceAdded(int deviceId) {
    }

    @Override
    public void onInputDeviceRemoved(int deviceId) {
        try {
            nativeDeviceRemoved(deviceId);
        } catch (Throwable ignored) {
        }
    }

    @Override
    public void onInputDeviceChanged(int deviceId) {
    }
}
