default: firmware

firmware:
    cargo objcopy --release -- -O binary firmware.bin
    @echo "binary generated"

debug:
    cargo objcopy --release -- -O binary firmware.bin
    @echo "binary generated"

flash: firmware
    openocd -f board/ti_mspm0_launchpad.cfg -c \
        "init; halt; \
        flash write_image erase firmware.bin 0x00000000 bin; \
        reset run; exit;"

gdb:
    openocd -f board/ti_mspm0_launchpad.cfg -c \
        "init; halt; \
        flash write_image erase firmware.bin 0x00000000 bin; \
        reset run;"

clean:
    cargo clean
    rm -f firmware.bin



