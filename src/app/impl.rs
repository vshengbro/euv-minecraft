use super::*;

/// Inherent implementation of [`EuvCraftApp`].
impl EuvCraftApp {
    /// Builds the native window and rendering configuration for desktop or headless execution.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to configure software rendering for headless tests.
    ///
    /// # Returns
    ///
    /// - `AppConfig` - Configured `euv` application settings.
    pub fn build_config(headless: bool) -> AppConfig {
        Self::build_config_for(headless, false)
    }

    /// Builds the native window and rendering configuration with optional mobile viewport sizing.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to configure software rendering for headless tests.
    /// - `bool` - Whether to launch in compact mobile landscape preview dimensions.
    ///
    /// # Returns
    ///
    /// - `AppConfig` - Configured `euv` application settings.
    pub fn build_config_for(headless: bool, mobile_preview: bool) -> AppConfig {
        let mut config: AppConfig = AppConfig::default();
        config
            .get_mut_window()
            .set_title(APP_WINDOW_TITLE.to_string());
        let (width, height): (u32, u32) = if mobile_preview {
            (MOBILE_PREVIEW_WIDTH, MOBILE_PREVIEW_HEIGHT)
        } else {
            (APP_WINDOW_WIDTH, APP_WINDOW_HEIGHT)
        };
        config.get_mut_window().set_size(width, height);
        config
            .get_mut_window()
            .set_min_window_size(APP_MIN_WIDTH, APP_MIN_HEIGHT);
        let render_cfg: RenderConfig = if headless {
            RenderConfig::software()
        } else {
            let mut cfg: RenderConfig = RenderConfig::hardware_direct();
            cfg.set_present_mode(PresentMode::Immediate);
            cfg
        };
        config.get_mut_window().set_render(render_cfg);
        if headless {
            config.set_mode(AppMode::Headless);
        }
        config
    }

    /// Launches the EuvCraft application loop in either desktop Metal or headless mode.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to run a short headless frame verification instead of a desktop window.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Ok when the application exits cleanly.
    pub fn run(headless: bool) -> Result<(), PlatformError> {
        Self::run_with_mode(headless, false)
    }

    /// Launches the EuvCraft application loop with optional mobile touch preview mode.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to run a short headless frame verification.
    /// - `bool` - Whether to start in mobile touch preview layout.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Ok when the application exits cleanly.
    pub fn run_with_mode(headless: bool, mobile_preview: bool) -> Result<(), PlatformError> {
        Self::run_with_showcase(headless, mobile_preview, None)
    }

    /// Launches the EuvCraft application loop with optional mobile layout and showcase preset.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to run a short headless frame verification.
    /// - `bool` - Whether to start in mobile touch preview layout.
    /// - `Option<&str>` - Optional deterministic showcase preset key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Ok when the application exits cleanly.
    pub fn run_with_showcase(
        headless: bool,
        mobile_preview: bool,
        showcase: Option<&str>,
    ) -> Result<(), PlatformError> {
        let config: AppConfig = Self::build_config_for(headless, mobile_preview);
        let mut app: App = App::new(config)?;
        app.set_fps_limit(None);
        let mut scene: MinecraftScene =
            MinecraftScene::create_with_mobile(headless, mobile_preview);
        if let Some(preset) = showcase {
            scene.apply_showcase_preset(preset);
        }
        scene.bind_safe_area_signal(app.safe_area_signal());
        let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
        app.attach_game_host(host.clone());
        let viewport_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Paint::Background(Color::rgb(12, 16, 22))
        };
        app.mount(move || host.mount_viewport(viewport_style));
        if headless {
            let _: FrameStats = app.run_frames(Some(3))?;
        } else {
            let _: FrameStats = app.run_frames(None)?;
        }
        Ok(())
    }

    /// Creates an embedded mobile `App` backed by a simulated host `PlatformKind` for Android/iOS bridges.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target mobile host platform kind.
    /// - `RenderMode` - Requested rendering pipeline mode.
    ///
    /// # Returns
    ///
    /// - `Result<App, PlatformError>` - Configured application runtime ready for surface attachment.
    pub fn create_mobile_app(
        platform: PlatformKind,
        mode: RenderMode,
    ) -> Result<App, PlatformError> {
        let mut config: AppConfig = Self::build_config_for(false, true);
        if mode == RenderMode::Software {
            config.get_mut_window().set_render(RenderConfig::software());
        } else {
            let mut render_cfg: RenderConfig = RenderConfig::hardware_direct();
            render_cfg.set_present_mode(PresentMode::VSync);
            config.get_mut_window().set_render(render_cfg);
        }
        let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
            platform,
            1.0,
            SafeAreaInsets::default(),
        ));
        let mut app: App = App::with_platform(config, backend)?;
        app.set_fps_limit(None);
        let mut scene: MinecraftScene = MinecraftScene::create_with_mobile(false, true);
        scene.bind_safe_area_signal(app.safe_area_signal());
        let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
        app.attach_game_host(host.clone());
        let viewport_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Paint::Background(Color::rgb(12, 16, 22))
        };
        app.mount(move || host.mount_viewport(viewport_style));
        Ok(app)
    }

    /// Entrypoint invoked by the binary target, parsing `--headless`, `--mobile`, and `--showcase=<preset>`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run_cli() {
        let cli_args: Vec<String> = args().collect();
        let headless: bool = cli_args.iter().any(|arg: &String| arg == HEADLESS_FLAG);
        let mobile_preview: bool = cli_args.iter().any(|arg: &String| arg == MOBILE_FLAG);
        let showcase: Option<&str> = cli_args
            .iter()
            .find_map(|arg: &String| arg.strip_prefix(SHOWCASE_FLAG_PREFIX));
        if let Err(err) = Self::run_with_showcase(headless, mobile_preview, showcase) {
            eprintln!("EuvCraft launch failed: {err:?}");
            exit(1);
        }
    }
}
