import serial

ser = serial.Serial("/dev/ttyACM0", baudrate=115200)
print(ser.name)
print("waiting for input")
print(res := ser.read_until(b"E"))
