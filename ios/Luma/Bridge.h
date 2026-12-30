#include <stdint.h>
int32_t luma_search_score(const char *query, const char *title);
char *luma_git_sync(const char *path, const char *url, const char *token);
void luma_git_error_free(char *message);
#include <stdbool.h>
#include <stddef.h>
size_t luma_theme_count(void);
uint32_t luma_theme_color(size_t index, size_t slot);
bool luma_theme_dark(size_t index);
const char *luma_theme_name(size_t index);
const char *luma_theme_id(size_t index);
char *luma_markdown_html(const char *source);
void luma_markdown_free(char *html);
