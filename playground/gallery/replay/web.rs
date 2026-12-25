use super::*;

impl Driver<'_> {
    // Return to the Windows message loop between calls. A COM completion
    // must never be awaited from inside a GPUI window update.
    pub(crate) fn web_step(&mut self, phase: &mut usize) -> Result<bool> {
        use glass::WebStatus;
        self.draw(0.04);
        match *phase {
            0 => {
                self.hit("view", 2)?;
                self.demo(Demo::Web)?;
                self.hit("reset-example", 0)?;
                self.hit("live-help", 0)?;
                ensure!(self.gallery().help.live);
            }
            1..=3 => {
                match self.gallery().help.status {
                    None | Some(WebStatus::Loading) => return Ok(false),
                    Some(WebStatus::Failed) => anyhow::bail!(
                        "WebView2 failed loading chapter {}",
                        self.gallery().help.index
                    ),
                    Some(WebStatus::Unavailable) => {
                        ensure!(
                            std::env::var_os("GLASS_REQUIRE_WEBVIEW").is_none(),
                            "Required WebView2 runtime missing"
                        );
                        self.hit("try-tip", 0)?;
                        self.hit("guide-next", 0)?;
                        self.hit("try-tip", 0)?;
                        ensure!(self.gallery().help.index == 1);
                        self.hit("live-help", 0)?;
                        self.hit("reset-example", 0)?;
                        self.hit("view", 0)?;
                        println!("Verified offline help fallback without WebView2");
                        return Ok(true);
                    }
                    Some(WebStatus::Ready) => {}
                }
                let Ok(actual) = self.rect("help-web-child", 0) else {
                    return Ok(false);
                };
                let target = self.rect("reader-slot", 0)?;
                ensure!(
                    (actual.left() - target.left()).abs() < px(2.)
                        && (actual.top() - target.top()).abs() < px(2.)
                        && (actual.size.width - target.size.width).abs() < px(2.)
                        && (actual.size.height - target.size.height).abs() < px(2.),
                    "Native bounds {actual:?} differ from host {target:?}"
                );
                match *phase {
                    1 => self.hit("guide-next", 0)?,
                    2 => {
                        ensure!(self.gallery().help.index == 1);
                        self.hit("guide-prev", 0)?;
                        self.hit("guide-next", 0)?;
                        self.hit("guide-next", 0)?;
                    }
                    _ => {
                        ensure!(self.gallery().help.index == 2);
                        self.hit("hide-web", 1)?;
                        ensure!(self.rect("help-web-child", 0).is_err());
                        self.hit("hide-web", 1)?;
                        ensure!(self.rect("help-web-child", 0).is_ok());
                        self.demo(Demo::Charts)?;
                    }
                }
            }
            _ => {
                ensure!(
                    glass::capture::web_windows() == 0,
                    "WebView2 child outlived page"
                );
                self.hit("view", 0)?;
                println!("Verified WebView2 navigation, titles, bounds, hide, show and release");
                return Ok(true);
            }
        }
        *phase += 1;
        Ok(false)
    }
}
