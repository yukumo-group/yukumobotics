#include "differential_chassis.h"
#include <FastLED.h>
#include <Wire.h>
#include <string.h>
#include <stdlib.h>

// USB 与板载蓝牙模块共用 Serial。模块拔掉后树莓派仍可通过 USB 发送同一套整行命令。
// Model B：车类教程彩灯多为 GPIO2，部分底板为 GPIO13。两路都写。
static const uint8_t RGB_PIN_A = 2;
static const uint8_t RGB_PIN_B = 13;
static const uint8_t BUZZER_PIN = 3;
static const uint8_t DEFAULT_SPEED = 40;
static const float MAX_MM_S = 300.0f;
static const float MAX_SPIN_RAD_S = 2.0f;
static const unsigned long MOTION_TIMEOUT_MS = 400;
static const unsigned long MOTION_REFRESH_MS = 40;
static const uint8_t LINE_MAX = 64;

Tank tank;
static CRGB rgbA[1];
static CRGB rgbB[1];
static bool moving = false;
static unsigned long lastMotionMs = 0;
static unsigned long lastRefreshMs = 0;
static unsigned long beepUntilMs = 0;
static uint8_t tankSpeed = DEFAULT_SPEED;
static char lineBuf[LINE_MAX];
static uint8_t lineLen = 0;
static float lastLeftMmS = 0.0f;
static float lastRightMmS = 0.0f;
static float lastVx = 0.0f;
static float lastOmega = 0.0f;
static bool lastWasDrive = false;

static float percentToMmS(int percent)
{
  if (percent > 100)
  {
    percent = 100;
  }
  else if (percent < -100)
  {
    percent = -100;
  }
  return ((float)percent / 100.0f) * MAX_MM_S;
}

static float speedToMmS(void)
{
  return percentToMmS((int)tankSpeed);
}

static float speedToSpin(void)
{
  return ((float)tankSpeed / 100.0f) * MAX_SPIN_RAD_S;
}

static void rgbWrite(uint8_t r, uint8_t g, uint8_t b)
{
  rgbA[0] = CRGB(r, g, b);
  rgbB[0] = CRGB(r, g, b);
  FastLED.show();
}

static void stopBeep(void)
{
  noTone(BUZZER_PIN);
  beepUntilMs = 0;
}

static void applyMotion(void)
{
  if (lastWasDrive)
  {
    tank.drive(lastLeftMmS, lastRightMmS);
  }
  else
  {
    tank.move(lastVx, lastOmega);
  }
  lastRefreshMs = millis();
}

static void clearMotion(void)
{
  lastLeftMmS = 0.0f;
  lastRightMmS = 0.0f;
  lastVx = 0.0f;
  lastOmega = 0.0f;
  lastWasDrive = false;
  moving = false;
}

static void stopMotors(void)
{
  clearMotion();
  tank.move(0.0f, 0.0f);
}

static void haltMotors(void)
{
  clearMotion();
  tank.stop();
}

static void startMove(float vx, float omega)
{
  if ((vx == 0.0f) && (omega == 0.0f))
  {
    stopMotors();
    return;
  }
  lastVx = vx;
  lastOmega = omega;
  lastWasDrive = false;
  applyMotion();
  moving = true;
  lastMotionMs = millis();
}

static void startDrive(float left_mm_s, float right_mm_s)
{
  if ((left_mm_s == 0.0f) && (right_mm_s == 0.0f))
  {
    stopMotors();
    return;
  }
  lastLeftMmS = left_mm_s;
  lastRightMmS = right_mm_s;
  lastWasDrive = true;
  applyMotion();
  moving = true;
  lastMotionMs = millis();
}

static void replyOk(const char *msg)
{
  Serial.print(F("OK"));
  if (msg && msg[0])
  {
    Serial.print(' ');
    Serial.print(msg);
  }
  Serial.print(F("\r\n"));
}

static void replyErr(const char *msg)
{
  Serial.print(F("ERR "));
  Serial.print(msg);
  Serial.print(F("\r\n"));
}

static bool i2cPresent(uint8_t addr)
{
  Wire.beginTransmission(addr);
  return Wire.endTransmission() == 0;
}

static bool wireRead(uint8_t addr, uint8_t reg, uint8_t *data, uint8_t len)
{
  Wire.beginTransmission(addr);
  Wire.write(reg);
  if (Wire.endTransmission() != 0)
  {
    return false;
  }
  delayMicroseconds(200);
  if (Wire.requestFrom(addr, len) != len)
  {
    return false;
  }
  for (uint8_t i = 0; i < len; i++)
  {
    data[i] = (uint8_t)Wire.read();
  }
  return true;
}

static bool wireWrite(uint8_t addr, uint8_t reg, const uint8_t *data, uint8_t len)
{
  Wire.beginTransmission(addr);
  Wire.write(reg);
  for (uint8_t i = 0; i < len; i++)
  {
    Wire.write(data[i]);
  }
  return Wire.endTransmission() == 0;
}

static void printScan(void)
{
  Serial.print(F("OK i2c"));
  bool any = false;
  for (uint8_t addr = 1; addr < 127; addr++)
  {
    if (i2cPresent(addr))
    {
      Serial.print(F(" 0x"));
      if (addr < 16)
      {
        Serial.print('0');
      }
      Serial.print(addr, HEX);
      any = true;
    }
  }
  if (!any)
  {
    Serial.print(F(" none"));
  }
  Serial.print(F("\r\n"));
}

static void printPins(void)
{
  Serial.print(F("OK rgb=2/13 buzzer="));
  Serial.print(BUZZER_PIN);
  Serial.print(F(" i2c=0x"));
  Serial.print(DEV_ADDR, HEX);
  Serial.print(F(" proto=line"));
  Serial.print(F("\r\n"));
}

static bool parseInt(char *text, int *out)
{
  if (!text || !*text)
  {
    return false;
  }
  char *end = nullptr;
  long value = strtol(text, &end, 10);
  if (end == text || *end != '\0')
  {
    return false;
  }
  *out = (int)value;
  return true;
}

static char *nextToken(char **cursor)
{
  char *start = *cursor;
  while (*start == ' ' || *start == '\t')
  {
    start++;
  }
  if (*start == '\0')
  {
    *cursor = start;
    return nullptr;
  }
  char *end = start;
  while (*end && *end != ' ' && *end != '\t')
  {
    end++;
  }
  if (*end)
  {
    *end = '\0';
    *cursor = end + 1;
  }
  else
  {
    *cursor = end;
  }
  return start;
}

static void handleLine(char *line)
{
  while (*line == ' ' || *line == '\t')
  {
    line++;
  }
  if (*line == '\0')
  {
    return;
  }
  for (char *p = line; *p; p++)
  {
    if (*p >= 'a' && *p <= 'z')
    {
      *p = (char)(*p - 32);
    }
  }

  char *cursor = line;
  char *cmd = nextToken(&cursor);
  if (!cmd)
  {
    return;
  }

  if (strcmp(cmd, "PING") == 0)
  {
    replyOk("pong");
    return;
  }
  if (strcmp(cmd, "SCAN") == 0)
  {
    printScan();
    return;
  }
  if (strcmp(cmd, "PINS") == 0)
  {
    printPins();
    return;
  }
  if (strcmp(cmd, "I2CR") == 0)
  {
    int addr = 0, reg = 0, len = 0;
    if (!parseInt(nextToken(&cursor), &addr) || !parseInt(nextToken(&cursor), &reg) ||
        !parseInt(nextToken(&cursor), &len) || addr < 1 || addr > 126 || reg < 0 ||
        reg > 255 || len < 1 || len > 8)
    {
      replyErr("i2cr");
      return;
    }
    uint8_t data[8];
    if (!wireRead((uint8_t)addr, (uint8_t)reg, data, (uint8_t)len))
    {
      replyErr("i2cr");
      return;
    }
    Serial.print(F("OK"));
    for (int i = 0; i < len; i++)
    {
      Serial.print(' ');
      Serial.print(data[i]);
    }
    Serial.print(F("\r\n"));
    return;
  }
  if (strcmp(cmd, "I2CW") == 0)
  {
    int addr = 0, reg = 0;
    if (!parseInt(nextToken(&cursor), &addr) || !parseInt(nextToken(&cursor), &reg) ||
        addr < 1 || addr > 126 || reg < 0 || reg > 255)
    {
      replyErr("i2cw");
      return;
    }
    uint8_t data[8];
    uint8_t len = 0;
    while (len < 8)
    {
      char *tok = nextToken(&cursor);
      if (!tok)
      {
        break;
      }
      int value = 0;
      if (!parseInt(tok, &value) || value < -128 || value > 255)
      {
        replyErr("i2cw");
        return;
      }
      data[len++] = (uint8_t)value;
    }
    if (len < 1 || !wireWrite((uint8_t)addr, (uint8_t)reg, data, len))
    {
      replyErr("i2cw");
      return;
    }
    replyOk("");
    return;
  }
  if (strcmp(cmd, "STOP") == 0 || strcmp(cmd, "S") == 0)
  {
    stopMotors();
    replyOk("");
    return;
  }
  if (strcmp(cmd, "HALT") == 0)
  {
    haltMotors();
    replyOk("");
    return;
  }
  if (strcmp(cmd, "RGB") == 0)
  {
    int r = 0, g = 0, b = 0;
    if (!parseInt(nextToken(&cursor), &r) || !parseInt(nextToken(&cursor), &g) ||
        !parseInt(nextToken(&cursor), &b) || r < 0 || r > 255 || g < 0 || g > 255 ||
        b < 0 || b > 255)
    {
      replyErr("rgb");
      return;
    }
    rgbWrite((uint8_t)r, (uint8_t)g, (uint8_t)b);
    replyOk("");
    return;
  }
  if (strcmp(cmd, "BEEP") == 0)
  {
    int freq = 0, ms = 0;
    if (!parseInt(nextToken(&cursor), &freq) || !parseInt(nextToken(&cursor), &ms) ||
        freq < 0 || freq > 8000 || ms < 0 || ms > 5000)
    {
      replyErr("beep");
      return;
    }
    if (freq == 0 || ms == 0)
    {
      stopBeep();
    }
    else
    {
      tone(BUZZER_PIN, (unsigned int)freq);
      beepUntilMs = millis() + (unsigned long)ms;
    }
    replyOk("");
    return;
  }
  if (strcmp(cmd, "SPEED") == 0)
  {
    int speed = 0;
    if (!parseInt(nextToken(&cursor), &speed) || speed < 0 || speed > 100)
    {
      replyErr("speed");
      return;
    }
    tankSpeed = (uint8_t)speed;
    replyOk("");
    return;
  }
  if (strcmp(cmd, "MOTOR") == 0)
  {
    int left = 0, right = 0;
    if (!parseInt(nextToken(&cursor), &left) || !parseInt(nextToken(&cursor), &right) ||
        left < -100 || left > 100 || right < -100 || right > 100)
    {
      replyErr("motor");
      return;
    }
    startDrive(percentToMmS(left), percentToMmS(right));
    replyOk("");
    return;
  }
  if (strcmp(cmd, "F") == 0)
  {
    startMove(speedToMmS(), 0.0f);
    replyOk("");
    return;
  }
  if (strcmp(cmd, "B") == 0)
  {
    startMove(-speedToMmS(), 0.0f);
    replyOk("");
    return;
  }
  if (strcmp(cmd, "L") == 0)
  {
    startMove(0.0f, -speedToSpin());
    replyOk("");
    return;
  }
  if (strcmp(cmd, "R") == 0)
  {
    startMove(0.0f, speedToSpin());
    replyOk("");
    return;
  }
  replyErr("cmd");
}

void setup()
{
  pinMode(BUZZER_PIN, OUTPUT);
  digitalWrite(BUZZER_PIN, LOW);
  FastLED.addLeds<WS2812, RGB_PIN_A, GRB>(rgbA, 1);
  FastLED.addLeds<WS2812, RGB_PIN_B, GRB>(rgbB, 1);
  FastLED.setBrightness(64);
  rgbWrite(0, 0, 0);
  Serial.begin(9600);
  tank.begin(TANK_CHASSIS);
  tank.set_offset(1, 1, 0.14);
  tank.set_offset(2, 2, 0.05);
  stopMotors();
  printPins();
  Serial.println(F("OK ready"));
}

void loop()
{
  while (Serial.available() > 0)
  {
    char ch = (char)Serial.read();
    if (ch == '\r')
    {
      continue;
    }
    if (ch == '\n')
    {
      lineBuf[lineLen] = '\0';
      handleLine(lineBuf);
      lineLen = 0;
      continue;
    }
    if (lineLen + 1 < LINE_MAX)
    {
      lineBuf[lineLen++] = ch;
    }
    else
    {
      lineLen = 0;
      replyErr("line");
    }
  }

  unsigned long now = millis();
  if (moving && (now - lastMotionMs) >= MOTION_TIMEOUT_MS)
  {
    stopMotors();
  }
  else if (moving && (now - lastRefreshMs) >= MOTION_REFRESH_MS)
  {
    applyMotion();
  }
  if (beepUntilMs != 0 && (long)(now - beepUntilMs) >= 0)
  {
    stopBeep();
  }
}
