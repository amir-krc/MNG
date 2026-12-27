package dev.nullui;

import android.app.NativeActivity;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

/** A NativeActivity that types: input methods need a Java view to write to. */
public class NullUiActivity extends NativeActivity {
    private final Handler handler = new Handler(Looper.getMainLooper());
    private View input;
    private int keyboard;
    /** Text the input method is still composing, already sent to the app. */
    private String composing = "";

    private native int nativeKeyboard();
    private native void nativeText(int codePoint);
    private native void nativeDelete();

    private final Runnable poll = new Runnable() {
        @Override
        public void run() {
            syncKeyboard();
            tick();
            handler.postDelayed(this, 100);
        }
    };

    /** Called about ten times a second while the activity is in front. */
    protected void tick() {}

    @Override
    protected void onCreate(Bundle saved) {
        try {
            // NativeActivity loads the library without telling Java.
            System.loadLibrary(getPackageManager()
                    .getActivityInfo(getComponentName(), PackageManager.GET_META_DATA)
                    .metaData.getString("android.app.lib_name"));
        } catch (PackageManager.NameNotFoundException error) {
            throw new IllegalStateException(error);
        }
        super.onCreate(saved);
        input = new InputView(this);
        addContentView(input, new ViewGroup.LayoutParams(1, 1));
    }

    @Override
    protected void onResume() {
        super.onResume();
        handler.post(poll);
    }

    @Override
    protected void onPause() {
        handler.removeCallbacks(poll);
        super.onPause();
    }

    private void syncKeyboard() {
        int wanted = nativeKeyboard();
        if (wanted == keyboard) {
            return;
        }
        keyboard = wanted;
        InputMethodManager manager =
                (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
        if ((wanted & 1) != 0) {
            composing = "";
            input.requestFocus();
            manager.restartInput(input);
            manager.showSoftInput(input, 0);
        } else {
            manager.hideSoftInputFromWindow(input.getWindowToken(), 0);
        }
    }

    /** Takes back what was being composed and types {@code text} instead. */
    private void replace(CharSequence text) {
        for (int i = composing.codePointCount(0, composing.length()); i > 0; i--) {
            nativeDelete();
        }
        for (int i = 0; i < text.length(); ) {
            int code = Character.codePointAt(text, i);
            nativeText(code);
            i += Character.charCount(code);
        }
    }

    private void delete(int count) {
        composing = "";
        for (int i = 0; i < count; i++) {
            nativeDelete();
        }
    }

    private final class InputView extends View {
        InputView(Context context) {
            super(context);
            setFocusable(true);
            setFocusableInTouchMode(true);
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return true;
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo info) {
            info.inputType = InputType.TYPE_CLASS_TEXT;
            info.imeOptions = EditorInfo.IME_ACTION_DONE
                    | EditorInfo.IME_FLAG_NO_EXTRACT_UI
                    | EditorInfo.IME_FLAG_NO_FULLSCREEN;
            return new Connection(this);
        }
    }

    private final class Connection extends BaseInputConnection {
        Connection(View view) {
            super(view, false);
        }

        @Override
        public boolean commitText(CharSequence text, int cursor) {
            replace(text);
            composing = "";
            return true;
        }

        @Override
        public boolean setComposingText(CharSequence text, int cursor) {
            replace(text);
            composing = text.toString();
            return true;
        }

        @Override
        public boolean setComposingRegion(int start, int end) {
            return true;
        }

        @Override
        public boolean finishComposingText() {
            composing = "";
            return true;
        }

        @Override
        public boolean deleteSurroundingText(int before, int after) {
            delete(before);
            return true;
        }

        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            if (event.getAction() != KeyEvent.ACTION_DOWN) {
                return true;
            }
            if (event.getKeyCode() == KeyEvent.KEYCODE_DEL) {
                delete(1);
            } else if (event.getUnicodeChar() != 0) {
                composing = "";
                nativeText(event.getUnicodeChar());
            }
            return true;
        }

        @Override
        public boolean performEditorAction(int action) {
            InputMethodManager manager =
                    (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
            manager.hideSoftInputFromWindow(input.getWindowToken(), 0);
            return true;
        }
    }
}
