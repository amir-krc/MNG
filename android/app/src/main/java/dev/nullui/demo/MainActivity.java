package dev.nullui.demo;

import android.content.res.AssetFileDescriptor;
import android.media.AudioAttributes;
import android.media.MediaPlayer;
import android.util.Log;

import dev.nullui.NullUiActivity;

import java.io.IOException;

/** Plays the track that the Rust screen controls. */
public final class MainActivity extends NullUiActivity {
    private MediaPlayer player;
    private boolean failed;

    private native boolean nativePlaying();
    private native int nativeTakeSeek();
    private native void nativeProgress(int position, int duration);

    @Override
    protected void tick() {
        if (player == null && !failed) {
            load();
        }
        if (player == null) {
            return;
        }
        int seek = nativeTakeSeek();
        if (seek >= 0) {
            player.seekTo(seek);
        }
        if (nativePlaying() != player.isPlaying()) {
            if (player.isPlaying()) {
                player.pause();
            } else {
                player.start();
            }
        }
        nativeProgress(player.getCurrentPosition(), player.getDuration());
    }

    private void load() {
        MediaPlayer loading = new MediaPlayer();
        try (AssetFileDescriptor file = getAssets().openFd("track.mp3")) {
            loading.setAudioAttributes(new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build());
            loading.setDataSource(
                    file.getFileDescriptor(), file.getStartOffset(), file.getLength());
            loading.setLooping(true);
            loading.prepare();
            player = loading;
        } catch (IOException error) {
            Log.e("NullUI", "cannot play the track", error);
            loading.release();
            failed = true;
        }
    }

    @Override
    protected void onPause() {
        if (player != null && player.isPlaying()) {
            player.pause();
        }
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (player != null) {
            player.release();
            player = null;
        }
        super.onDestroy();
    }
}
