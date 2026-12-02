/* An unprivileged, single-origin WebKitGTK window. No desktop IPC is
 * available to page JavaScript. The parent pipe is a one-way lifetime lease. */
#include <glib-unix.h>
#include <glib/gstdio.h>
#include <libsoup/soup.h>
#include <gtk/gtk.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <webkit2/webkit2.h>

#define MAX_URI_BYTES 4096
#define FILTER_ID "vessel-same-origin"

typedef struct {
    GtkWidget *window;
    GtkEntry *address;
    GtkLabel *notice;
    GtkWidget *back;
    GtkWidget *forward;
    WebKitWebView *view;
    GUri *origin;
    const char *initial_uri;
    gboolean ready;
} Browser;

static int default_port(const char *scheme)
{
    return g_str_equal(scheme, "https") ? 443 : 80;
}

static int effective_port(GUri *uri)
{
    const int port = g_uri_get_port(uri);
    return port == -1 ? default_port(g_uri_get_scheme(uri)) : port;
}

static GUri *parse_http_uri(const char *value)
{
    if (!value || !*value || strlen(value) > MAX_URI_BYTES)
        return NULL;
    for (const unsigned char *p = (const unsigned char *)value; *p; p++) {
        if (*p <= ' ' || *p == 0x7f || *p == '\\')
            return NULL;
    }
    GUri *uri = g_uri_parse(value, G_URI_FLAGS_NONE, NULL);
    if (!uri)
        return NULL;
    const char *scheme = g_uri_get_scheme(uri);
    const char *host = g_uri_get_host(uri);
    if (!scheme || !(g_str_equal(scheme, "http") || g_str_equal(scheme, "https"))
        || !host || !*host || g_uri_get_userinfo(uri) != NULL || g_uri_get_port(uri) == 0) {
        g_uri_unref(uri);
        return NULL;
    }
    /* WHATWG-normalized ASCII from the parent. Apply the same narrow
     * authority alphabet to subsequent input and WebKit policy callbacks. */
    for (const char *p = host; *p; p++) {
        if (!(g_ascii_isalnum(*p) || *p == '-' || *p == '.' || *p == ':')) {
            g_uri_unref(uri);
            return NULL;
        }
    }
    return uri;
}

static gboolean allowed(Browser *browser, const char *value)
{
    GUri *candidate = parse_http_uri(value);
    if (!candidate)
        return FALSE;
    const gboolean matches =
        g_str_equal(g_uri_get_scheme(candidate), g_uri_get_scheme(browser->origin))
        && g_ascii_strcasecmp(g_uri_get_host(candidate), g_uri_get_host(browser->origin)) == 0
        && effective_port(candidate) == effective_port(browser->origin);
    g_uri_unref(candidate);
    return matches;
}

static void set_notice(Browser *browser, const char *text)
{
    gtk_label_set_text(browser->notice, text);
}

static gboolean decide_policy(WebKitWebView *view, WebKitPolicyDecision *decision,
                              WebKitPolicyDecisionType type, Browser *browser)
{
    (void)view;
    gboolean permitted = FALSE;
    switch (type) {
    case WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION: {
        WebKitNavigationAction *action = webkit_navigation_policy_decision_get_navigation_action(
            WEBKIT_NAVIGATION_POLICY_DECISION(decision));
        WebKitURIRequest *request = webkit_navigation_action_get_request(action);
        permitted = allowed(browser, webkit_uri_request_get_uri(request));
        break;
    }
    case WEBKIT_POLICY_DECISION_TYPE_RESPONSE: {
        WebKitResponsePolicyDecision *response = WEBKIT_RESPONSE_POLICY_DECISION(decision);
        WebKitURIResponse *uri_response = webkit_response_policy_decision_get_response(response);
        SoupMessageHeaders *headers = webkit_uri_response_get_http_headers(uri_response);
        const char *disposition = headers ? soup_message_headers_get_one(headers, "Content-Disposition") : NULL;
        permitted = allowed(browser, webkit_uri_response_get_uri(uri_response))
            && webkit_response_policy_decision_is_mime_type_supported(response)
            && !(disposition && g_ascii_strncasecmp(disposition, "attachment", 10) == 0);
        break;
    }
    case WEBKIT_POLICY_DECISION_TYPE_NEW_WINDOW_ACTION:
        break;
    }
    if (permitted) {
        webkit_policy_decision_use(decision);
    } else {
        webkit_policy_decision_ignore(decision);
        set_notice(browser, "Navigation blocked by this window’s origin policy.");
    }
    return TRUE;
}

static gboolean deny_permission(WebKitWebView *view, WebKitPermissionRequest *request, Browser *browser)
{
    (void)view;
    webkit_permission_request_deny(request);
    set_notice(browser, "Site permission denied.");
    return TRUE;
}

static gboolean deny_file_chooser(WebKitWebView *view, WebKitFileChooserRequest *request, Browser *browser)
{
    (void)view;
    webkit_file_chooser_request_cancel(request);
    set_notice(browser, "File selection is unavailable in this window.");
    return TRUE;
}

static gboolean deny_authentication(WebKitWebView *view, WebKitAuthenticationRequest *request, Browser *browser)
{
    (void)view;
    webkit_authentication_request_cancel(request);
    set_notice(browser, "Browser authentication request denied.");
    return TRUE;
}

static void deny_download(WebKitWebContext *context, WebKitDownload *download, Browser *browser)
{
    (void)context;
    webkit_download_cancel(download);
    set_notice(browser, "Download blocked.");
}

static gboolean deny_context_menu(WebKitWebView *view, WebKitContextMenu *menu,
                                  GdkEvent *event, WebKitHitTestResult *hit, Browser *browser)
{
    (void)view;
    (void)menu;
    (void)event;
    (void)hit;
    (void)browser;
    return TRUE;
}

static gboolean deny_dialog(WebKitWebView *view, WebKitScriptDialog *dialog, Browser *browser)
{
    (void)view;
    (void)dialog;
    set_notice(browser, "Page dialog blocked.");
    return TRUE;
}

static void address_entered(GtkEntry *entry, Browser *browser)
{
    const char *uri = gtk_entry_get_text(entry);
    if (allowed(browser, uri)) {
        set_notice(browser, "");
        webkit_web_view_load_uri(browser->view, uri);
    } else {
        set_notice(browser, "Enter a URL on this window’s original HTTP(S) origin.");
    }
}

static void update_navigation(WebKitWebView *view, WebKitLoadEvent event, Browser *browser)
{
    if (event == WEBKIT_LOAD_COMMITTED) {
        const char *uri = webkit_web_view_get_uri(view);
        if (allowed(browser, uri))
            gtk_entry_set_text(browser->address, uri);
    }
    gtk_widget_set_sensitive(browser->back, webkit_web_view_can_go_back(view));
    gtk_widget_set_sensitive(browser->forward, webkit_web_view_can_go_forward(view));
}

static gboolean show_load_failure(WebKitWebView *view, WebKitLoadEvent event,
                                  const char *uri, GError *error, Browser *browser)
{
    (void)view;
    (void)event;
    (void)uri;
    if (!g_error_matches(error, WEBKIT_POLICY_ERROR, WEBKIT_POLICY_ERROR_FRAME_LOAD_INTERRUPTED_BY_POLICY_CHANGE)
        && !g_error_matches(error, WEBKIT_NETWORK_ERROR, WEBKIT_NETWORK_ERROR_CANCELLED))
        set_notice(browser, "Page could not be loaded.");
    return TRUE;
}

static void go_back(GtkButton *button, Browser *browser)
{
    (void)button;
    webkit_web_view_go_back(browser->view);
}

static void go_forward(GtkButton *button, Browser *browser)
{
    (void)button;
    webkit_web_view_go_forward(browser->view);
}

static void reload(GtkButton *button, Browser *browser)
{
    (void)button;
    webkit_web_view_reload(browser->view);
}

static GtkWidget *nav_button(GtkWidget *bar, const char *label, GCallback callback, Browser *browser)
{
    GtkWidget *button = gtk_button_new_with_label(label);
    g_signal_connect(button, "clicked", callback, browser);
    gtk_box_pack_start(GTK_BOX(bar), button, FALSE, FALSE, 0);
    return button;
}

static void window_destroyed(GtkWidget *window, Browser *browser)
{
    (void)window;
    browser->window = NULL;
    gtk_main_quit();
}

static gboolean parent_closed(gint fd, GIOCondition condition, gpointer data)
{
    (void)fd;
    (void)condition;
    Browser *browser = data;
    if (browser->window)
        gtk_widget_destroy(browser->window);
    return G_SOURCE_REMOVE;
}

static void build_window(Browser *browser, WebKitWebContext *context)
{
    browser->window = gtk_window_new(GTK_WINDOW_TOPLEVEL);
    gtk_window_set_title(GTK_WINDOW(browser->window), "Vessel Isolated WebView");
    gtk_window_set_default_size(GTK_WINDOW(browser->window), 980, 700);
    g_signal_connect(browser->window, "destroy", G_CALLBACK(window_destroyed), browser);

    GtkWidget *content = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
    gtk_container_add(GTK_CONTAINER(browser->window), content);
    GtkWidget *bar = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 6);
    gtk_container_set_border_width(GTK_CONTAINER(bar), 6);
    gtk_box_pack_start(GTK_BOX(content), bar, FALSE, FALSE, 0);
    browser->back = nav_button(bar, "Back", G_CALLBACK(go_back), browser);
    browser->forward = nav_button(bar, "Forward", G_CALLBACK(go_forward), browser);
    (void)nav_button(bar, "Reload", G_CALLBACK(reload), browser);
    gtk_widget_set_sensitive(browser->back, FALSE);
    gtk_widget_set_sensitive(browser->forward, FALSE);
    browser->address = GTK_ENTRY(gtk_entry_new());
    gtk_entry_set_max_length(browser->address, MAX_URI_BYTES);
    gtk_entry_set_text(browser->address, browser->initial_uri);
    gtk_box_pack_start(GTK_BOX(bar), GTK_WIDGET(browser->address), TRUE, TRUE, 0);
    g_signal_connect(browser->address, "activate", G_CALLBACK(address_entered), browser);
    browser->notice = GTK_LABEL(gtk_label_new(""));
    gtk_box_pack_start(GTK_BOX(content), GTK_WIDGET(browser->notice), FALSE, FALSE, 0);

    browser->view = WEBKIT_WEB_VIEW(webkit_web_view_new_with_context(context));
    gtk_box_pack_start(GTK_BOX(content), GTK_WIDGET(browser->view), TRUE, TRUE, 0);
    WebKitSettings *settings = webkit_web_view_get_settings(browser->view);
    g_object_set(settings,
                 "enable-developer-extras", FALSE,
                 "enable-write-console-messages-to-stdout", FALSE,
                 "javascript-can-open-windows-automatically", FALSE,
                 "allow-file-access-from-file-urls", FALSE,
                 "allow-universal-access-from-file-urls", FALSE,
                 "enable-media-stream", FALSE,
                 "enable-webrtc", FALSE,
                 "enable-webgl", FALSE,
                 NULL);

    g_signal_connect(browser->view, "decide-policy", G_CALLBACK(decide_policy), browser);
    g_signal_connect(browser->view, "permission-request", G_CALLBACK(deny_permission), browser);
    g_signal_connect(browser->view, "run-file-chooser", G_CALLBACK(deny_file_chooser), browser);
    g_signal_connect(browser->view, "authenticate", G_CALLBACK(deny_authentication), browser);
    g_signal_connect(browser->view, "context-menu", G_CALLBACK(deny_context_menu), browser);
    g_signal_connect(browser->view, "script-dialog", G_CALLBACK(deny_dialog), browser);
    g_signal_connect(browser->view, "load-changed", G_CALLBACK(update_navigation), browser);
    g_signal_connect(browser->view, "load-failed", G_CALLBACK(show_load_failure), browser);
    g_signal_connect(context, "download-started", G_CALLBACK(deny_download), browser);
}

/* Anchor the content filter on the complete ASCII authority and slash.
 * The allowed origin cannot supply arbitrary regular expressions or JSON. */
static GBytes *origin_rules(GUri *origin)
{
    const char *host = g_uri_get_host(origin);
    const char *scheme = g_uri_get_scheme(origin);
    const gboolean ipv6 = strchr(host, ':') != NULL;
    GString *pattern = g_string_new("^");
    g_string_append_printf(pattern, "%s://", scheme);
    if (ipv6)
        g_string_append(pattern, "\\[");
    for (const char *p = host; *p; p++) {
        if (*p == '.')
            g_string_append_c(pattern, '\\');
        g_string_append_c(pattern, *p);
    }
    if (ipv6)
        g_string_append(pattern, "\\]");
    const int port = effective_port(origin);
    if (port == default_port(scheme))
        g_string_append_printf(pattern, "(:%d)?/", port);
    else
        g_string_append_printf(pattern, ":%d/", port);
    gchar *escaped_pattern = g_strescape(pattern->str, NULL);
    gchar *source = g_strdup_printf(
        "[{\"trigger\":{\"url-filter\":\".*\"},\"action\":{\"type\":\"block\"}},"
        "{\"trigger\":{\"url-filter\":\"%s\"},\"action\":{\"type\":\"ignore-previous-rules\"}}]",
        escaped_pattern);
    g_string_free(pattern, TRUE);
    g_free(escaped_pattern);
    return g_bytes_new_take(source, strlen(source));
}

static void filter_compiled(GObject *store, GAsyncResult *result, gpointer data)
{
    Browser *browser = data;
    WebKitUserContentFilter *filter = webkit_user_content_filter_store_save_finish(
        WEBKIT_USER_CONTENT_FILTER_STORE(store), result, NULL);
    if (!filter) {
        gtk_widget_destroy(browser->window);
        return;
    }
    webkit_user_content_manager_add_filter(webkit_web_view_get_user_content_manager(browser->view), filter);
    webkit_user_content_filter_unref(filter);

    gtk_widget_show_all(browser->window);
    if (fputs("READY\n", stdout) == EOF || fflush(stdout) != 0) {
        gtk_widget_destroy(browser->window);
        return;
    }
    browser->ready = TRUE;
    webkit_web_view_load_uri(browser->view, browser->initial_uri);
}

static void remove_filter_store(const char *path)
{
    GDir *directory = g_dir_open(path, 0, NULL);
    if (directory) {
        const char *name;
        while ((name = g_dir_read_name(directory)) != NULL) {
            gchar *child = g_build_filename(path, name, NULL);
            (void)g_remove(child);
            g_free(child);
        }
        g_dir_close(directory);
    }
    (void)g_rmdir(path);
}

int main(void)
{
    if (geteuid() == 0)
        return 2;
    /* A closing parent can disappear before READY is delivered. Continue
     * through the GTK shutdown path to remove the private filter store. */
    (void)signal(SIGPIPE, SIG_IGN);
    char line[MAX_URI_BYTES + 2];
    if (!fgets(line, sizeof(line), stdin))
        return 2;
    char *newline = strchr(line, '\n');
    if (!newline)
        return 2;
    *newline = '\0';
    GUri *origin = parse_http_uri(line);
    if (!origin)
        return 2;
    if (!gtk_init_check(NULL, NULL)) {
        g_uri_unref(origin);
        return 3;
    }

    WebKitWebContext *context = webkit_web_context_new_ephemeral();
    webkit_web_context_set_sandbox_enabled(context, TRUE);
    if (!webkit_web_context_get_sandbox_enabled(context) || !webkit_web_context_is_ephemeral(context)) {
        g_object_unref(context);
        g_uri_unref(origin);
        return 3;
    }
    WebKitWebsiteDataManager *manager = webkit_web_context_get_website_data_manager(context);
    webkit_website_data_manager_set_tls_errors_policy(manager, WEBKIT_TLS_ERRORS_POLICY_FAIL);
    webkit_website_data_manager_set_network_proxy_settings(manager, WEBKIT_NETWORK_PROXY_MODE_NO_PROXY, NULL);

    char *filter_path = g_dir_make_tmp("vessel-webview-filter-XXXXXX", NULL);
    if (!filter_path) {
        g_object_unref(context);
        g_uri_unref(origin);
        return 3;
    }

    Browser browser = { .origin = origin, .initial_uri = line };
    build_window(&browser, context);
    WebKitUserContentFilterStore *store = webkit_user_content_filter_store_new(filter_path);
    GBytes *rules = origin_rules(origin);
    webkit_user_content_filter_store_save(store, FILTER_ID, rules, NULL, filter_compiled, &browser);
    g_bytes_unref(rules);
    (void)g_unix_fd_add(STDIN_FILENO, G_IO_IN | G_IO_HUP | G_IO_ERR | G_IO_NVAL, parent_closed, &browser);
    gtk_main();

    g_object_unref(store);
    g_object_unref(context);
    remove_filter_store(filter_path);
    g_free(filter_path);
    g_uri_unref(origin);
    return browser.ready ? 0 : 3;
}
