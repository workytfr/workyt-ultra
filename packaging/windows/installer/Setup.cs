using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Threading;

internal sealed class Setup {
    enum Step { Welcome, Installing, Ready, Failed }
    readonly Window window;
    readonly string setup;
    readonly string folder = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", Product.Name);
    string Binary { get { return Path.Combine(folder, "workyt-ultra.exe"); } }
    readonly bool update;
    Step step;
    int exitCode = 1;
    bool Motion { get { return SystemParameters.ClientAreaAnimation && !SystemParameters.HighContrast; } }
    T Get<T>(string name) where T : class { return (T)window.FindName(name); }
    void Text(string name, string value) { Get<TextBlock>(name).Text = value; }

    [STAThread]
    public static int Main(string[] args) {
        try {
            if (args.Length != 1 || !File.Exists(args[0])) return 2;
            var app = new Application();
            var ui = new Setup(Path.GetFullPath(args[0]));
#if QA
            string shots = Environment.GetEnvironmentVariable("WORKYT_INSTALLER_SHOTS");
            if (!String.IsNullOrEmpty(shots)) return ui.Test(shots);
            if (Environment.GetEnvironmentVariable("WORKYT_INSTALLER_EXERCISE") == "1") ui.Exercise();
#endif
            app.Run(ui.window);
            return ui.exitCode;
        } catch (Exception ex) {
#if QA
            var shots = Environment.GetEnvironmentVariable("WORKYT_INSTALLER_SHOTS");
            if (!String.IsNullOrEmpty(shots)) {
                File.WriteAllText(Path.Combine(shots, "error.txt"), ex.ToString());
                return 2;
            }
#endif
            MessageBox.Show("Impossible de démarrer l’installation de Workyt Ultra.\n" + ex.Message,
                "Workyt Ultra", MessageBoxButton.OK, MessageBoxImage.Error);
            return 2;
        }
    }

    Setup(string installer) {
        setup = installer;
        update = File.Exists(Binary);
        using (Stream xaml = Assembly.GetExecutingAssembly().GetManifestResourceStream("Window.xaml"))
            window = (Window)XamlReader.Load(xaml);
        var bounds = SystemParameters.WorkArea;
        var scale = Math.Min(1, Math.Min(bounds.Width / window.Width, bounds.Height / window.Height));
        window.Width *= scale;
        window.Height *= scale;
        Get<Image>("Logo").Source = Picture("wordmark");
        Text("Version", "Version " + Product.Version + "    ·    Windows 64 bits");
        Get<FrameworkElement>("Caption").MouseLeftButtonDown += delegate(object sender, MouseButtonEventArgs e) {
            if (e.LeftButton == MouseButtonState.Pressed) window.DragMove();
        };
        Get<Button>("Minimize").Click += delegate { window.WindowState = WindowState.Minimized; };
        Get<Button>("Close").Click += delegate { window.Close(); };
        Get<Button>("Secondary").Click += delegate { window.Close(); };
        Get<Button>("Primary").Click += OnAction;
        Get<Button>("Primary").IsEnabledChanged += delegate { ResetPress(); };
        Get<Button>("Primary").PreviewMouseLeftButtonDown += delegate { Press(.97); };
        Get<Button>("Primary").PreviewMouseLeftButtonUp += delegate { Press(1); };
        Get<Button>("Primary").LostMouseCapture += delegate { ResetPress(); };
        window.Closing += delegate(object sender, System.ComponentModel.CancelEventArgs e) {
            if (step == Step.Installing) e.Cancel = true;
        };
        window.PreviewKeyDown += delegate(object sender, KeyEventArgs e) {
            if (e.Key == Key.Escape && step != Step.Installing) window.Close();
        };
        window.Loaded += delegate { Show(Step.Welcome, true); };
    }

    static BitmapImage Picture(string name) {
        return new BitmapImage(new Uri("pack://application:,,,/" + name + ".png"));
    }

    static void Transition(Animatable target, DependencyProperty property, double from, double to,
                           int duration, int delay) {
        var keys = new DoubleAnimationUsingKeyFrames {
            BeginTime = TimeSpan.FromMilliseconds(delay), FillBehavior = FillBehavior.Stop
        };
        keys.KeyFrames.Add(new DiscreteDoubleKeyFrame(from, KeyTime.FromTimeSpan(TimeSpan.Zero)));
        keys.KeyFrames.Add(new SplineDoubleKeyFrame(to, KeyTime.FromTimeSpan(TimeSpan.FromMilliseconds(duration)),
            new KeySpline(.23, 1, .32, 1)));
        target.SetValue(property, from);
        keys.Completed += delegate { target.SetValue(property, to); };
        target.BeginAnimation(property, keys);
    }

    void Reveal(string name, int delay) {
        FrameworkElement element = Get<FrameworkElement>(name);
        // Effacer la valeur animée de l’étape précédente avant le départ décalé.
        element.BeginAnimation(UIElement.OpacityProperty, null);
        element.Opacity = 0;
        var fade = new DoubleAnimationUsingKeyFrames { BeginTime = TimeSpan.FromMilliseconds(delay) };
        fade.KeyFrames.Add(new DiscreteDoubleKeyFrame(0, KeyTime.FromTimeSpan(TimeSpan.Zero)));
        fade.KeyFrames.Add(new SplineDoubleKeyFrame(1, KeyTime.FromTimeSpan(TimeSpan.FromMilliseconds(200)),
            new KeySpline(.23,1,.32,1)));
        element.BeginAnimation(UIElement.OpacityProperty, fade);
        var slide = new TranslateTransform();
        element.RenderTransform = slide;
        if (Motion) Transition(slide, TranslateTransform.YProperty, 8, 0, 240, delay);
    }

    void ResetPress() { Press(1); }
    void Press(double target) {
        var button = Get<Button>("Primary");
        var transform = button.RenderTransform as ScaleTransform;
        if (transform == null) button.RenderTransform = transform = new ScaleTransform();
        if (!Motion) {
            button.RenderTransform = Transform.Identity;
            return;
        }
        Transition(transform, ScaleTransform.ScaleXProperty, transform.ScaleX, target, 120, 0);
        Transition(transform, ScaleTransform.ScaleYProperty, transform.ScaleY, target, 120, 0);
    }

    void Show(Step next, bool animate) {
        step = next;
        bool ready = step == Step.Ready, busy = step == Step.Installing;
        Get<Button>("Close").IsEnabled = !busy;
        Get<StackPanel>("Actions").Visibility = busy ? Visibility.Collapsed : Visibility.Visible;
        Get<CheckBox>("Desktop").Visibility = busy || ready ? Visibility.Collapsed : Visibility.Visible;
        Get<Border>("Success").Visibility = ready ? Visibility.Visible : Visibility.Collapsed;
        Get<Button>("Secondary").Content = ready ? "Fermer" : "Annuler";
        Get<Image>("Foxy").Source = Picture(ready ? "bravo" : busy ? "fiche" : "lecture");
        var glide = Get<TranslateTransform>("Glide");
        glide.BeginAnimation(TranslateTransform.XProperty, null);
        Get<StackPanel>("Activity").Visibility = busy ? Visibility.Visible : Visibility.Collapsed;
        Get<Border>("Rail").Visibility = Motion ? Visibility.Visible : Visibility.Collapsed;
        if (busy && Motion && animate) {
            glide.BeginAnimation(TranslateTransform.XProperty, new DoubleAnimation(-110,360,TimeSpan.FromSeconds(1.2)) {
                RepeatBehavior=RepeatBehavior.Forever
            });
        }
        Text("Footer", ready ? "Disponible dans le menu Démarrer" : "Pour ta session Windows, sans droits administrateur");
        switch (next) {
            case Step.Welcome:
                Text("Eyebrow", update ? "01   MISE À JOUR" : "01   INSTALLATION");
                Text("TitleOne", update ? "Mettre à jour" : "Bienvenue sur");
                Text("TitleTwo", "Workyt Ultra");
                Text("Description", update ? "Ferme Workyt Ultra avant de continuer. Tes fiches restent à leur emplacement." :
                    "Crée tes fiches de révision, illustre tes cours et entraîne-toi, même hors connexion.");
                Text("PrimaryText", update ? "Mettre à jour" : "Installer Workyt Ultra");
                break;
            case Step.Installing:
                Text("Eyebrow", "02   EN COURS");
                Text("TitleOne", "Préparation de");
                Text("TitleTwo", "ton espace");
                Text("Description", "Workyt Ultra installe l’éditeur, les modèles et les exemples sur ton ordinateur.");
                break;
            case Step.Ready:
                Text("Eyebrow", "03   TERMINÉ");
                Text("TitleOne", "Tout est prêt");
                Text("TitleTwo", "pour réviser !");
                Text("Description", "Ouvre Workyt Ultra pour créer une fiche. Le guide et les exemples sont aussi dans le menu Démarrer.");
                Text("PrimaryText", "Ouvrir Workyt Ultra");
                break;
            case Step.Failed:
                Text("Eyebrow", "INSTALLATION INTERROMPUE");
                Text("TitleOne", "Installation");
                Text("TitleTwo", "inachevée");
                Text("Description", "Ferme Workyt Ultra, vérifie l’espace disque disponible, puis réessaie.");
                Text("PrimaryText", "Réessayer");
                break;
        }
        if (animate && Motion) {
            Reveal("Copy", 0);
            Reveal("Foxy", 50);
            if (ready) {
                Reveal("Success", 100);
                var tick = Get<System.Windows.Shapes.Path>("Done");
                tick.StrokeDashArray = new DoubleCollection { 12, 12 };
                tick.StrokeDashOffset = 12;
                tick.BeginAnimation(System.Windows.Shapes.Shape.StrokeDashOffsetProperty,
                    new DoubleAnimation(12, 0, TimeSpan.FromMilliseconds(220)) {
                        BeginTime = TimeSpan.FromMilliseconds(170)
                    });
            }
        }
        if (animate && !busy) Get<Button>("Primary").Focus();
    }

    int Install(bool desktop) {
        // NSIS reste l’unique responsable des fichiers, raccourcis et associations.
        var info = new ProcessStartInfo(setup, desktop ? "/S /DESKTOP" : "/S") {
            UseShellExecute = false, WorkingDirectory = AppDomain.CurrentDomain.BaseDirectory
        };
        using (var child = Process.Start(info)) {
            child.WaitForExit();
            if (child.ExitCode != 0) return child.ExitCode;
        }
        return File.Exists(Binary) && File.Exists(Path.Combine(folder, "Uninstall.exe")) ? 0 : 2;
    }

    async void OnAction(object sender, RoutedEventArgs e) {
        if (step == Step.Installing) return;
        if (step == Step.Ready) {
            try {
                Process.Start(new ProcessStartInfo(Binary) { WorkingDirectory = folder, UseShellExecute = false });
                window.Close();
            } catch (Exception) {
                Text("Description", "Workyt Ultra est installé. Essaie de l’ouvrir depuis le menu Démarrer.");
            }
            return;
        }
        bool desktop = Get<CheckBox>("Desktop").IsChecked == true;
        Show(Step.Installing, true);
        try {
            exitCode = await Task.Run(() => Install(desktop));
        } catch (Exception) {
            exitCode = 2;
        }
        Show(exitCode == 0 ? Step.Ready : Step.Failed, true);
    }

#if QA
    // Les captures et la validation automatisée n’existent que dans les builds isolés.
    void Exercise() {
        window.ShowActivated = false;
        window.ShowInTaskbar = false;
        window.Opacity = 0;
        window.ContentRendered += async delegate {
            if (step != Step.Welcome) return;
            await Task.Delay(450);
            Get<CheckBox>("Desktop").IsChecked = true;
            Get<Button>("Primary").RaiseEvent(new RoutedEventArgs(Button.ClickEvent));
            for (int i = 0; i < 900 && step == Step.Installing; i++) await Task.Delay(100);
            await Task.Delay(500);
            if (step != Step.Ready) {
                step = Step.Failed;
                exitCode = 2;
            }
            window.Close();
        };
    }

    int Test(string folder) {
        var surface = Get<Grid>("Surface");
        foreach (Step stage in Enum.GetValues(typeof(Step))) {
            Show(stage,false);
            surface.Measure(new Size(872,586));
            surface.Arrange(new Rect(0,0,872,586));
            surface.UpdateLayout();
            var image = new RenderTargetBitmap(872,586,96,96,PixelFormats.Pbgra32);
            image.Render(surface);
            var png = new PngBitmapEncoder();
            png.Frames.Add(BitmapFrame.Create(image));
            using (var output=File.Create(Path.Combine(folder,stage+".png"))) png.Save(output);
        }
        return 0;
    }
#endif
}
