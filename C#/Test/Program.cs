using Ninja;

class Program
{
    static async Task Main(string[] args)
    {
        using var manager = new Manager();

        var result = manager.ListShurikens(withState: true);
if (result.IsSuccess)
{
    foreach (var shuriken in result.Shurikens!)
    {
        Console.WriteLine($"{shuriken.Name}: {shuriken.State}");
    }
}
else
{
    foreach (var error in result.GetErrors()!)
    {
        Console.WriteLine($"Error: {error}");
    }
}

    manager.StopShuriken("mysql");
    manager.StopShuriken("caddy");
    }
}