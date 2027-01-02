# Desktop and mobile UI (.NET)

WPF, WinUI 3 and .NET MAUI practices that affect correctness and responsiveness. Check each framework's current "what's new" and deprecation notes before upgrading; controls are deprecated and removed across releases.

## 1. Shared MVVM rules

- Views bind to view models; view models expose state through `INotifyPropertyChanged` and actions through `ICommand`. Keep platform types (controls, dispatchers, windows) out of view models so they can be unit-tested.
- Prefer a source-generated MVVM library (for example CommunityToolkit.Mvvm `[ObservableProperty]` and `[RelayCommand]`) over hand-written boilerplate; it raises `CanExecuteChanged` through `NotifyCanExecuteChanged`.
- Use async commands (`AsyncRelayCommand`) for I/O. Bind busy indicators to the command's running state, disable the command while running unless concurrent runs are intended, support cancellation, and surface exceptions to the user instead of losing them.
- Use `ObservableCollection<T>` for lists the UI displays and changes incrementally; replace the whole collection (or use a batched range helper) for large reloads to avoid one notification per item.
- Collections and bound properties must be changed on the UI thread. Do the work off the UI thread with `await`, then update bound state after the `await` returns to the UI context; marshal explicitly with the dispatcher only when code runs on a background thread.
- Never block the UI thread: no `.Result`, `.Wait()` or `Thread.Sleep` in handlers, and no synchronous I/O. Use `async void` only for event handlers, with a try/catch.
- Unsubscribe from long-lived events and messengers (or use weak references) to avoid leaking views.

```csharp
public sealed partial class OrdersViewModel(IOrderApi api) : ObservableObject
{
    public ObservableCollection<OrderRow> Orders { get; } = [];

    [ObservableProperty] private string? _error;

    [RelayCommand(IncludeCancelCommand = true)]
    private async Task LoadAsync(CancellationToken ct)
    {
        Error = null;
        try
        {
            var rows = await api.GetOrdersAsync(ct);   // off the UI thread inside the API client
            Orders.Clear();
            foreach (var row in rows) Orders.Add(row); // back on the UI context after await
        }
        catch (OperationCanceledException) { }
        catch (HttpRequestException ex) { Error = $"Could not load orders: {ex.Message}"; }
    }
}
```

## 2. WPF

- UI virtualisation is on by default for `ListBox` and `ListView` with data-bound items. Keep it working: do not put the list inside a `ScrollViewer` or `StackPanel` that gives it infinite height, avoid grouping unless `VirtualizingPanel.IsVirtualizingWhenGrouping` is set, and keep `ScrollViewer.CanContentScroll` true.
- Enable container recycling (`VirtualizingPanel.VirtualizationMode="Recycling"`) for long lists; enable virtualisation explicitly for `TreeView` and for custom `ItemsControl` panels (`VirtualizingStackPanel`).
- Use `Dispatcher.InvokeAsync` to marshal work to the UI thread from background code; avoid synchronous `Dispatcher.Invoke`, which can deadlock.
- Check binding errors in the debugger output or the XAML binding failures window; treat them as defects.
- Use `Freezable` resources (brushes, geometries) frozen where shared, and avoid heavy visual trees in item templates.

## 3. WinUI 3 (Windows App SDK)

### Packaging

| Model | Use when | Notes |
|---|---|---|
| Packaged (MSIX), the WinUI 3 default | Store or managed distribution, clean install and update | Package identity enables notifications, background tasks, share targets, file and protocol associations and other identity-dependent features |
| Packaged with external location | Existing installer must stay, but identity-dependent features are needed | Sparse package registered alongside your own installer |
| Unpackaged | xcopy or existing installer, no identity-dependent features | Set `WindowsPackageType` to `None`; deploy the Windows App SDK runtime (framework-dependent) or self-contained |

Decide packaging, distribution channel (Store, enterprise, direct download) and Windows App SDK deployment mode (framework-dependent or self-contained) together, and test the installer on a clean machine.

### Adaptive layout

- Design for window sizes, not device types. Use `VisualStateManager` with `AdaptiveTrigger MinWindowWidth` breakpoints (for example 0, 640 and 1008 effective pixels) to change layout: navigation pane mode, columns, and which panels are visible.
- Use `Grid` with star sizing and `RelativePanel` for reflow; avoid fixed pixel widths. Test with text scaling, high contrast and both light and dark themes.
- Use `NavigationView` with `PaneDisplayMode` adapting to width rather than custom navigation.

### Verifying the app launches

Treat launch as a test with an objective result, not a visual impression:

1. Build the configuration you ship (Release, packaged or unpackaged, target architecture).
2. Install it as a user would (MSIX install or the installer) on a clean test machine or VM.
3. Launch from a script: for packaged apps through the app's user model ID (`explorer.exe shell:AppsFolder\<PackageFamilyName>!App`), for unpackaged apps through the executable.
4. Pass only when, within a time limit, the process is running, a top-level window with the expected title exists, and a UI automation smoke check (Appium Windows driver or UI Automation) finds a known control. Fail on any crash, an Application event log error for the process, or a missing Windows App SDK runtime dialog.
5. Keep the script in CI for release builds and capture a screenshot and logs as evidence.

## 4. .NET MAUI

### Compiled bindings

- **Should:** Set `x:DataType` on pages, templates and other elements where the binding context changes, so bindings are compiled: faster at runtime, checked at build time, and required for trimming and Native AOT. Fix `XC0022` and related warnings rather than suppressing them.
- Set `x:DataType` at the same level as `BindingContext`; inside `DataTemplate`s set it to the item type.
- Bindings that set `Source` can be compiled too when `MauiEnableXamlCBindingWithSourceCompilation` is enabled; check every binding is annotated first.
- In code, use the expression-based `SetBinding` overloads rather than string paths.

### Lists and virtualisation

- Use `CollectionView` (or `CarouselView`) for lists; it virtualises. Do not place it inside a `ScrollView` or `StackLayout` that measures it at infinite height, which disables virtualisation.
- Use `ItemSizingStrategy="MeasureFirstItem"` for uniform rows, lightweight templates, image caching and incremental loading (`RemainingItemsThreshold`) for long lists.

### Navigation

- Use Shell for most apps: URI-based routes, flyout and tab structure, `GoToAsync` with query parameters, and `IQueryAttributable` on view models to receive parameters. Register detail pages with `Routing.RegisterRoute`.
- Use `NavigationPage` with `INavigation` only for simple stack-based apps without Shell. Do not mix both approaches in one navigation tree.
- Pass identifiers between pages, not large objects, so pages can be restored and deep-linked.

### Deprecated controls and APIs

| Deprecated | Since | Replace with |
|---|---|---|
| `ListView` and its cells (`TextCell`, `ImageCell`, `SwitchCell`, `EntryCell`, `ViewCell`) | .NET 10 | `CollectionView` with a `DataTemplate` |
| `TableView` | .NET 10 | `CollectionView` or a layout of controls |
| `Frame` | .NET 9 | `Border` (with `StrokeShape` for rounded corners) and `Shadow` |
| `MessagingCenter` | Internal from .NET 10 | `WeakReferenceMessenger` from CommunityToolkit.Mvvm |
| `Page.IsBusy` | Obsolete in .NET 10 | `ActivityIndicator` bound to a view-model state |
| Xamarin.Forms compatibility renderers | .NET MAUI | Handlers and mappers |

Run the build with warnings as errors on upgrade so obsolete API use is found by the compiler. The [mobile-engineering](../../mobile-engineering/SKILL.md) skill covers store policies, permissions and platform release checks that also apply to MAUI apps.
