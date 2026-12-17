using UnrealBuildTool;

public class KANJORUN : ModuleRules
{
    public KANJORUN(ReadOnlyTargetRules Target) : base(Target)
    {
        PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
        PublicDependencyModuleNames.AddRange(new string[]
        {
            "Core", "CoreUObject", "Engine", "InputCore",
            "EnhancedInput", "ChaosVehicles", "ChaosVehiclesCore",
            "UMG", "Slate", "SlateCore"
        });
    }
}
