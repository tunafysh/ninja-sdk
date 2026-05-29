namespace Ninja;

using System;
using System.Runtime.InteropServices;
using Ninja.Native;

/// <summary>
/// High-level manager for Ninja operations.
/// Provides ergonomic wrappers around the native FFI with automatic error handling.
/// </summary>
public class Manager : IDisposable
{
    private IntPtr _manager;
    private bool _disposed;

    /// <summary>
    /// Initializes a new Manager instance.
    /// </summary>
    /// <exception cref="InvalidOperationException">Thrown if manager creation fails.</exception>
    public Manager()
    {
        NinjaNative.ClearLastError();
        _manager = NinjaNative.ManagerNew(out IntPtr error);
        
        if (_manager == IntPtr.Zero)
        {
            ThrowIfError(error);
            throw new InvalidOperationException("Failed to create manager");
        }
    }

    /// <summary>
    /// Starts a shuriken synchronously.
    /// </summary>
    public int StartShuriken(string name)
    {
        ThrowIfDisposed();
        int result = NinjaNative.StartShurikenSync(_manager, name, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Starts a shuriken asynchronously.
    /// </summary>
    public Task<int> StartShurikenAsync(string name)
    {
        ThrowIfDisposed();
        return NinjaNative.StartShurikenAsync(_manager, name);
    }

    /// <summary>
    /// Stops a shuriken synchronously.
    /// </summary>
    public int StopShuriken(string name)
    {
        ThrowIfDisposed();
        int result = NinjaNative.StopShurikenSync(_manager, name, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Stops a shuriken asynchronously.
    /// </summary>
    public Task<int> StopShurikenAsync(string name)
    {
        ThrowIfDisposed();
        return NinjaNative.StopShurikenAsync(_manager, name);
    }

    /// <summary>
    /// Refreshes all shurikens synchronously.
    /// </summary>
    public int RefreshShurikens()
    {
        ThrowIfDisposed();
        int result = NinjaNative.RefreshShurikensSync(_manager, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Refreshes all shurikens asynchronously.
    /// </summary>
    public Task<int> RefreshShurikensAsync()
    {
        ThrowIfDisposed();
        return NinjaNative.RefreshShurikensAsync(_manager);
    }

    /// <summary>
    /// Removes a shuriken synchronously.
    /// </summary>
    public int RemoveShuriken(string name)
    {
        ThrowIfDisposed();
        int result = NinjaNative.RemoveShurikenSync(_manager, name, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Removes a shuriken asynchronously.
    /// </summary>
    public Task<int> RemoveShurikenAsync(string name)
    {
        ThrowIfDisposed();
        return NinjaNative.RemoveShurikenAsync(_manager);
    }

    /// <summary>
    /// Forges a shuriken synchronously.
    /// </summary>
    public int ForgeShuriken(string metaJson, string srcPath, string outputDir)
    {
        ThrowIfDisposed();
        int result = NinjaNative.ForgeShurikenSync(_manager, metaJson, srcPath, outputDir, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Forges a shuriken asynchronously.
    /// </summary>
    public Task<int> ForgeShurikenAsync(string metaJson, string srcPath, string outputDir)
    {
        ThrowIfDisposed();
        return NinjaNative.ForgeShurikenAsync(_manager, metaJson, srcPath, outputDir);
    }

    /// <summary>
    /// Installs a shuriken synchronously.
    /// </summary>
    public int InstallShuriken(string path)
    {
        ThrowIfDisposed();
        int result = NinjaNative.InstallShurikenSync(_manager, path, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Installs a shuriken asynchronously.
    /// </summary>
    public Task<int> InstallShurikenAsync(string path)
    {
        ThrowIfDisposed();
        return NinjaNative.InstallShurikenAsync(_manager, path);
    }

    /// <summary>
    /// Writes options to a TOML file synchronously.
    /// </summary>
    public int WriteOptionsToml(string name, string tomlStr)
    {
        ThrowIfDisposed();
        int result = NinjaNative.WriteOptionsTomlSync(_manager, name, tomlStr, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Writes options to a TOML file asynchronously.
    /// </summary>
    public Task<int> WriteOptionsTomlAsync(string name, string tomlStr)
    {
        ThrowIfDisposed();
        return NinjaNative.WriteOptionsTomlAsync(_manager, name, tomlStr);
    }

    /// <summary>
    /// Resets the engine synchronously.
    /// </summary>
    public int ResetEngine()
    {
        ThrowIfDisposed();
        int result = NinjaNative.ResetEngineSync(_manager, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Resets the engine asynchronously.
    /// </summary>
    public Task<int> ResetEngineAsync()
    {
        ThrowIfDisposed();
        return NinjaNative.ResetEngineAsync(_manager);
    }

    /// <summary>
    /// Gets all projects synchronously.
    /// </summary>
    public int GetProjects()
    {
        ThrowIfDisposed();
        int result = NinjaNative.GetProjectsSync(_manager, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Gets all projects asynchronously.
    /// </summary>
    public Task<int> GetProjectsAsync()
    {
        ThrowIfDisposed();
        return NinjaNative.GetProjectsAsync(_manager);
    }

    /// <summary>
    /// Gets all shurikens from registry synchronously.
    /// </summary>
    public int RegistryGetAllShurikens()
    {
        ThrowIfDisposed();
        int result = NinjaNative.RegistryGetAllShurikensSync(_manager, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Gets all shurikens from registry asynchronously.
    /// </summary>
    public Task<int> RegistryGetAllShurikensAsync()
    {
        ThrowIfDisposed();
        return NinjaNative.RegistryGetAllShurikensAsync(_manager);
    }

    /// <summary>
    /// Gets a specific shuriken from registry synchronously.
    /// </summary>
    public int RegistryGetShuriken(string name)
    {
        ThrowIfDisposed();
        int result = NinjaNative.RegistryGetShurikenSync(_manager, name, out IntPtr error);
        ThrowIfError(error);
        return result;
    }

    /// <summary>
    /// Gets a specific shuriken from registry asynchronously.
    /// </summary>
    public Task<int> RegistryGetShurikenAsync(string name)
    {
        ThrowIfDisposed();
        return NinjaNative.RegistryGetShurikenAsync(_manager, name);
    }

    /// <summary>
    /// Disposes the manager and frees resources.
    /// </summary>
    public void Dispose()
    {
        Dispose(true);
        GC.SuppressFinalize(this);
    }

    /// <summary>
    /// Protected dispose method.
    /// </summary>
    protected virtual void Dispose(bool disposing)
    {
        if (!_disposed)
        {
            if (_manager != IntPtr.Zero)
            {
                NinjaNative.ManagerFree(_manager);
                _manager = IntPtr.Zero;
            }
            _disposed = true;
        }
    }

    /// <summary>
    /// Finalizer to ensure cleanup.
    /// </summary>
    ~Manager()
    {
        Dispose(false);
    }

    private void ThrowIfDisposed()
    {
        if (_disposed)
        {
            throw new ObjectDisposedException(nameof(Manager));
        }
    }

    private static void ThrowIfError(IntPtr error)
    {
        if (NinjaNative.HasError())
        {
            string errorMsg = NinjaNative.GetLastErrorString();
            NinjaNative.ClearLastError();
            if (error != IntPtr.Zero)
            {
                Marshal.FreeHGlobal(error);
            }
            throw new InvalidOperationException($"Ninja operation failed: {errorMsg}");
        }
        if (error != IntPtr.Zero)
        {
            Marshal.FreeHGlobal(error);
        }
    }
}
