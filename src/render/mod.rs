pub use html::{escape_html, render_html, render_html_with_options, HtmlRenderer};
pub use template::render_full_page;

#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// true: 将 SoftBreak 渲染为 <br />\n；false: 渲染为标准 \n
    pub hard_breaks: bool,
    /// 是否阻止 javascript:/vbscript:/不安全 data: 等危险链接协议
    pub sanitize_urls: bool,
    /// 是否在整页模板中渲染目录侧边栏
    pub render_toc: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            hard_breaks: false,
            sanitize_urls: true,
            render_toc: true,
        }
    }
}

pub mod html;
pub mod template;