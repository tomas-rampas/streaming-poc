# Check current CPU governor (power management policy)
cat /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor

# This probably shows "powersave" or "schedutil"
# which means the CPU slows down when it thinks you're idle

# Change to performance mode (requires root)
echo performance | sudo tee /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor

# Verify it changed
cat /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor

# Now run your benchmark again
cargo run --release

# After testing, you can change it back to save power
echo powersave | sudo tee /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor
