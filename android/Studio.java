package com.fareezcen.umastudio;

import android.app.Activity;
import android.content.*;
import android.net.Uri;
import android.os.Bundle;
import android.view.WindowInsets;
import android.webkit.*;
import android.widget.FrameLayout;
import android.widget.Toast;
import java.io.*;
import java.nio.charset.StandardCharsets;

public final class Studio extends Activity {
    private static final String EDITOR = "https://uma.invalid/";
    private static final int OPEN = 1, SAVE = 2;
    private WebView web;
    private ValueCallback<Uri[]> picker;
    private String pending;

    private void message(String text) {
        runOnUiThread(() -> Toast.makeText(Studio.this, text, Toast.LENGTH_SHORT).show());
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().setStatusBarColor(0xff15171e);
        getWindow().setNavigationBarColor(0xff15171e);
        FrameLayout root = new FrameLayout(this);
        web = new WebView(this);
        root.addView(web);
        setContentView(root);
        if (android.os.Build.VERSION.SDK_INT >= 35) {
            root.setOnApplyWindowInsetsListener((v, insets) -> {
                android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars()
                    | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                v.setPadding(bars.left, bars.top, bars.right, bars.bottom);
                return WindowInsets.CONSUMED;
            });
            root.requestApplyInsets();
        }
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setAllowFileAccess(false);
        s.setAllowContentAccess(true); // Storage Access Framework content URI selected by the user.
        s.setBlockNetworkLoads(true);
        web.setBackgroundColor(0xff15171e);
        web.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest req) {
                return true;
            }
            @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest req) {
                return new WebResourceResponse("text/plain","UTF-8",null);
            }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override public boolean onShowFileChooser(WebView v, ValueCallback<Uri[]> result, FileChooserParams params) {
                if (picker != null) picker.onReceiveValue(null);
                picker = result;
                Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("*/*");
                try { startActivityForResult(i, OPEN); }
                catch (ActivityNotFoundException e) {
                    picker.onReceiveValue(null);
                    picker = null;
                    message("The file picker is unavailable.");
                }
                return true;
            }
        });
        web.addJavascriptInterface(new Bridge(), "UmaAndroid");
        // Use a stable, isolated origin for localStorage without fetching a URL.
        try (Reader input = new InputStreamReader(getAssets().open("UmaStudio.html"), StandardCharsets.UTF_8)) {
            StringBuilder html = new StringBuilder();
            char[] buffer = new char[8192];
            int n;
            while ((n = input.read(buffer)) != -1) html.append(buffer, 0, n);
            web.loadDataWithBaseURL(EDITOR, html.toString(), "text/html", "UTF-8", null);
        } catch (IOException e) {
            message("Could not load the editor.");
        }
    }

    public final class Bridge {
        @JavascriptInterface public void copy(String prompt) {
            runOnUiThread(() -> getSystemService(ClipboardManager.class)
                .setPrimaryClip(ClipData.newPlainText("UmaStudio",prompt)));
        }

        @JavascriptInterface public void openAssistant(boolean codex) {
            runOnUiThread(() -> {
                Uri site = Uri.parse(codex ? "https://chatgpt.com/codex" : "https://chatgpt.com/");
                try { startActivity(new Intent(Intent.ACTION_VIEW,site)); }
                catch (ActivityNotFoundException e) { message("No browser is available."); }
            });
        }

        @JavascriptInterface public void save(String name, String data) {
            if (!name.matches("[a-zA-Z0-9_-]+[.](obj|uma[.]json)") || data.length()>4000000) return;
            runOnUiThread(() -> {
                if (pending!=null) return;
                pending=data;
                Intent i=new Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    .setType(name.endsWith(".obj") ? "application/octet-stream" : "application/json")
                    .putExtra(Intent.EXTRA_TITLE,name);
                try { startActivityForResult(i,SAVE); }
                catch (ActivityNotFoundException e) {
                    pending=null;
                    message("Storage is unavailable.");
                }
            });
        }
    }

    @Override protected void onActivityResult(int request,int result,Intent data) {
        super.onActivityResult(request,result,data);
        Uri file = (result==RESULT_OK && data!=null) ? data.getData() : null;
        if (file!=null && !"content".equals(file.getScheme())) file=null;
        if (request==OPEN && picker!=null) {
            picker.onReceiveValue(file==null ? null : new Uri[]{file});
            picker=null;
        } else if (request==SAVE) {
            String text=pending;
            pending=null;
            if (file==null) return;
            if (text==null) { message("Export interrupted. Please try again."); return; }
            final Uri uri=file;
            new Thread(() -> {
                try (OutputStream out=getContentResolver().openOutputStream(uri,"wt")) {
                    if (out==null) throw new IOException();
                    out.write(text.getBytes(StandardCharsets.UTF_8));
                } catch (Exception e) {
                    message("Could not write the file.");
                    return;
                }
                message("File saved.");
            }).start();
        }
    }

    @Override public void onBackPressed() {
        web.evaluateJavascript("typeof back==='function' && back()", handled -> {
            if (!"true".equals(handled)) finish();
        });
    }

    @Override protected void onDestroy() {
        web.destroy();
        super.onDestroy();
    }
}
