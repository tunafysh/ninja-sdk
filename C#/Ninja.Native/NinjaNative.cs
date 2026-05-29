namespace Ninja.Native;
using System.Runtime.InteropServices;

// Callback delegate for async operations
public delegate void AsyncCallback(int result, IntPtr userData);

internal static class ExternalMethods
{
    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_clear_last_error();

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_has_error();

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern IntPtr ninja_get_last_error_buf(IntPtr buf, UIntPtr buf_size);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern IntPtr ninja_last_error();

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_string_free(IntPtr s);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern IntPtr ninja_manager_new(IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_manager_free(IntPtr manager);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_start_shuriken_sync(IntPtr manager, IntPtr name, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_stop_shuriken_sync(IntPtr manager, IntPtr name, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_refresh_shurikens_sync(IntPtr manager, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_remove_shuriken_sync(IntPtr manager, IntPtr name, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_start_shuriken_async(IntPtr manager, IntPtr name, IntPtr callback, IntPtr user_data);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_stop_shuriken_async(IntPtr manager, IntPtr name, IntPtr callback, IntPtr user_data);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_refresh_shurikens_async(IntPtr manager, IntPtr callback, IntPtr user_data);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_remove_shuriken_async(IntPtr manager, IntPtr callback, IntPtr user_data);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_forge_shuriken_sync(IntPtr manager, IntPtr meta_json, IntPtr src_path, IntPtr output_dir, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_install_shuriken_sync(IntPtr manager, IntPtr path_ptr, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_write_options_toml_sync(IntPtr manager, IntPtr name, IntPtr toml_str, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_forge_shuriken_async(IntPtr manager, IntPtr meta_json, IntPtr src_path, IntPtr output_dir, IntPtr callback, IntPtr user_data);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_install_shuriken_async(IntPtr manager, IntPtr path_ptr, IntPtr callback, IntPtr user_data);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_write_options_toml_async(IntPtr manager, IntPtr name, IntPtr toml_str, IntPtr callback, IntPtr user_data);   

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_reset_engine_sync(IntPtr manager, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_reset_engine_async(IntPtr manager, IntPtr callback, IntPtr user_data);   

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_get_projects_sync(IntPtr manager, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_get_projects_async(IntPtr manager, IntPtr callback, IntPtr user_data);   

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_registry_get_all_shurikens_sync(IntPtr manager, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_registry_get_all_shurikens_async(IntPtr manager, IntPtr callback, IntPtr user_data);   

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_registry_get_shuriken_sync(IntPtr manager, IntPtr name, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_registry_get_shuriken_async(IntPtr manager, IntPtr name, IntPtr callback, IntPtr user_data);   

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern int ninja_list_shurikens_sync(IntPtr manager, bool with_state, IntPtr output, IntPtr out_err);

    [DllImport("ninja", CallingConvention = CallingConvention.Cdecl)]
    public static extern void ninja_list_shurikens_async(IntPtr manager, bool with_state, IntPtr callback, IntPtr user_data);
}

internal static class NinjaMarshal
{
    public static IntPtr String(string s)
        => Marshal.StringToHGlobalAnsi(s);

    public static string PtrToString(IntPtr ptr)
        => Marshal.PtrToStringAnsi(ptr) ?? string.Empty;

    public static void FreeString(IntPtr ptr)
        => Marshal.FreeHGlobal(ptr);
}

public class NinjaNative
{
    // Helper method to create task-based async operations
    private static Task<int> CreateAsyncTask(Action<AsyncCallback, IntPtr> asyncCall)
    {
        var tcs = new TaskCompletionSource<int>();
        var handle = GCHandle.Alloc(tcs);

        try
        {
            AsyncCallback callback = (result, userData) =>
            {
                try
                {
                    #pragma warning disable CS8600 // Converting null literal or possible null value to non-nullable type.
                    var target = (TaskCompletionSource<int>)GCHandle.FromIntPtr(userData).Target;
                    #pragma warning restore CS8600 // Converting null literal or possible null value to non-nullable type.
                    if (target == null)
                    {
                        throw new InvalidOperationException("TaskCompletionSource is null");
                    }
                    else {
                        target.SetResult(result);
                    }
                }
                catch (Exception ex)
                {
                    tcs.SetException(ex);
                }
                finally
                {
                    GCHandle.FromIntPtr(userData).Free();
                }
            };

            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            IntPtr userDataPtr = GCHandle.ToIntPtr(handle);

            asyncCall(callback, userDataPtr);
        }
        catch
        {
            handle.Free();
            throw;
        }

        return tcs.Task;
    }

    // Error Management
    public static void ClearLastError() => ExternalMethods.ninja_clear_last_error();

    public static bool HasError() => ExternalMethods.ninja_has_error() != 0;

    public static string GetLastError() => Marshal.PtrToStringAnsi(ExternalMethods.ninja_get_last_error_buf(IntPtr.Zero, UIntPtr.Zero)) ?? string.Empty;

    public static string GetLastErrorString() => Marshal.PtrToStringAnsi(ExternalMethods.ninja_last_error()) ?? string.Empty;

    public static void FreeString(IntPtr s) => ExternalMethods.ninja_string_free(s);

    // Manager Management
    public static IntPtr ManagerNew(out IntPtr error)
    {
        IntPtr err = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        IntPtr manager = ExternalMethods.ninja_manager_new(err);
        error = err;
        return manager;
    }

    public static void ManagerFree(IntPtr manager) => ExternalMethods.ninja_manager_free(manager);

    // Shuriken Sync Operations
    public static int StartShurikenSync(IntPtr manager, string name, out IntPtr error)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_start_shuriken_sync(manager, namePtr, errPtr);
        error = errPtr;
        NinjaMarshal.FreeString(namePtr);
        return result;
    }

    public static int StopShurikenSync(IntPtr manager, string name, out IntPtr error)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_stop_shuriken_sync(manager, namePtr, errPtr);
        error = errPtr;
        NinjaMarshal.FreeString(namePtr);
        return result;
    }

    public static int RefreshShurikensSync(IntPtr manager, out IntPtr error)
    {
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_refresh_shurikens_sync(manager, errPtr);
        error = errPtr;
        return result;
    }

    public static int RemoveShurikenSync(IntPtr manager, string name, out IntPtr error)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_remove_shuriken_sync(manager, namePtr, errPtr);
        error = errPtr;
        NinjaMarshal.FreeString(namePtr);
        return result;
    }

    // Shuriken Async Operations
    public static Task<int> StartShurikenAsync(IntPtr manager, string name)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_start_shuriken_async(manager, namePtr, callbackPtr, userData);
            NinjaMarshal.FreeString(namePtr);
        });
    }

    public static Task<int> StopShurikenAsync(IntPtr manager, string name)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_stop_shuriken_async(manager, namePtr, callbackPtr, userData);
            NinjaMarshal.FreeString(namePtr);
        });
    }

    public static Task<int> RefreshShurikensAsync(IntPtr manager)
    {
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_refresh_shurikens_async(manager, callbackPtr, userData);
        });
    }

    public static Task<int> RemoveShurikenAsync(IntPtr manager)
    {
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_remove_shuriken_async(manager, callbackPtr, userData);
        });
    }

    // Forge & Install Sync Operations
    public static int ForgeShurikenSync(IntPtr manager, string metaJson, string srcPath, string outputDir, out IntPtr error)
    {
        IntPtr metaPtr = NinjaMarshal.String(metaJson);
        IntPtr srcPtr = NinjaMarshal.String(srcPath);
        IntPtr outPtr = NinjaMarshal.String(outputDir);
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        
        int result = ExternalMethods.ninja_forge_shuriken_sync(manager, metaPtr, srcPtr, outPtr, errPtr);
        
        error = errPtr;
        NinjaMarshal.FreeString(metaPtr);
        NinjaMarshal.FreeString(srcPtr);
        NinjaMarshal.FreeString(outPtr);
        return result;
    }

    public static int InstallShurikenSync(IntPtr manager, string path, out IntPtr error)
    {
        IntPtr pathPtr = NinjaMarshal.String(path);
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_install_shuriken_sync(manager, pathPtr, errPtr);
        error = errPtr;
        NinjaMarshal.FreeString(pathPtr);
        return result;
    }

    public static int WriteOptionsTomlSync(IntPtr manager, string name, string tomlStr, out IntPtr error)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        IntPtr tomlPtr = NinjaMarshal.String(tomlStr);
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        
        int result = ExternalMethods.ninja_write_options_toml_sync(manager, namePtr, tomlPtr, errPtr);
        
        error = errPtr;
        NinjaMarshal.FreeString(namePtr);
        NinjaMarshal.FreeString(tomlPtr);
        return result;
    }

    // Forge & Install Async Operations
    public static Task<int> ForgeShurikenAsync(IntPtr manager, string metaJson, string srcPath, string outputDir)
    {
        IntPtr metaPtr = NinjaMarshal.String(metaJson);
        IntPtr srcPtr = NinjaMarshal.String(srcPath);
        IntPtr outPtr = NinjaMarshal.String(outputDir);
        
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_forge_shuriken_async(manager, metaPtr, srcPtr, outPtr, callbackPtr, userData);
            NinjaMarshal.FreeString(metaPtr);
            NinjaMarshal.FreeString(srcPtr);
            NinjaMarshal.FreeString(outPtr);
        });
    }

    public static Task<int> InstallShurikenAsync(IntPtr manager, string path)
    {
        IntPtr pathPtr = NinjaMarshal.String(path);
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_install_shuriken_async(manager, pathPtr, callbackPtr, userData);
            NinjaMarshal.FreeString(pathPtr);
        });
    }

    public static Task<int> WriteOptionsTomlAsync(IntPtr manager, string name, string tomlStr)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        IntPtr tomlPtr = NinjaMarshal.String(tomlStr);
        
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_write_options_toml_async(manager, namePtr, tomlPtr, callbackPtr, userData);
            NinjaMarshal.FreeString(namePtr);
            NinjaMarshal.FreeString(tomlPtr);
        });
    }

    // Engine Reset
    public static int ResetEngineSync(IntPtr manager, out IntPtr error)
    {
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_reset_engine_sync(manager, errPtr);
        error = errPtr;
        return result;
    }

    public static Task<int> ResetEngineAsync(IntPtr manager)
    {
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_reset_engine_async(manager, callbackPtr, userData);
        });
    }

    // Projects
    public static int GetProjectsSync(IntPtr manager, out IntPtr error)
    {
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_get_projects_sync(manager, errPtr);
        error = errPtr;
        return result;
    }

    public static Task<int> GetProjectsAsync(IntPtr manager)
    {
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_get_projects_async(manager, callbackPtr, userData);
        });
    }

    // Registry Operations
    public static int RegistryGetAllShurikensSync(IntPtr manager, out IntPtr error)
    {
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_registry_get_all_shurikens_sync(manager, errPtr);
        error = errPtr;
        return result;
    }

    public static Task<int> RegistryGetAllShurikensAsync(IntPtr manager)
    {
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_registry_get_all_shurikens_async(manager, callbackPtr, userData);
        });
    }

    public static int RegistryGetShurikenSync(IntPtr manager, string name, out IntPtr error)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        int result = ExternalMethods.ninja_registry_get_shuriken_sync(manager, namePtr, errPtr);
        error = errPtr;
        NinjaMarshal.FreeString(namePtr);
        return result;
    }

    public static Task<int> RegistryGetShurikenAsync(IntPtr manager, string name)
    {
        IntPtr namePtr = NinjaMarshal.String(name);
        return CreateAsyncTask((callback, userData) =>
        {
            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            ExternalMethods.ninja_registry_get_shuriken_async(manager, namePtr, callbackPtr, userData);
            NinjaMarshal.FreeString(namePtr);
        });
    }

    public static string ListShurikensSync(IntPtr manager, bool withState, out IntPtr error)
    {
        IntPtr outPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        IntPtr errPtr = Marshal.AllocHGlobal(Marshal.SizeOf<IntPtr>());
        
        int result = ExternalMethods.ninja_list_shurikens_sync(manager, withState, outPtr, errPtr);
        
        string output = string.Empty;
        if (result == 0)
        {
            IntPtr stringPtr = Marshal.ReadIntPtr(outPtr);
            if (stringPtr != IntPtr.Zero)
            {
                output = Marshal.PtrToStringAnsi(stringPtr) ?? string.Empty;
                FreeString(stringPtr);
            }
        }
        
        error = errPtr;
        Marshal.FreeHGlobal(outPtr);
        return output;
    }

    public static Task<string> ListShurikensAsync(IntPtr manager, bool withState)
    {
        var tcs = new TaskCompletionSource<string>();
        var handle = GCHandle.Alloc(tcs);

        try
        {
            AsyncCallback callback = (result, userData) =>
            {
                try
                {
                    #pragma warning disable CS8600
                    var target = (TaskCompletionSource<string>)GCHandle.FromIntPtr(userData).Target;
                    #pragma warning restore CS8600
                    if (target == null)
                    {
                        throw new InvalidOperationException("TaskCompletionSource is null");
                    }
                    else
                    {
                        target.SetResult(string.Empty);
                    }
                }
                catch (Exception ex)
                {
                    tcs.SetException(ex);
                }
                finally
                {
                    GCHandle.FromIntPtr(userData).Free();
                }
            };

            IntPtr callbackPtr = Marshal.GetFunctionPointerForDelegate(callback);
            IntPtr userDataPtr = GCHandle.ToIntPtr(handle);
            ExternalMethods.ninja_list_shurikens_async(manager, withState, callbackPtr, userDataPtr);
        }
        catch
        {
            handle.Free();
            throw;
        }

        return tcs.Task;
    }
}
