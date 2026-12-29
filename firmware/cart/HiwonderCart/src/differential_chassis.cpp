#include <stdint.h>
#include "differential_chassis.h"

#define PI 3.141592654f
static inline float linear_speed_to_rps(TankObjectTypeDef *self,  float speed)
{
    return speed / (PI * self->wheel_diameter) * self->correction_factor;
}

void Tank::begin(uint8_t type)
{
  if(type == SUSPENDEDTANK_CHASSIS){
    tank.shaft_length = SUSPENDEDTANK_SHAFT_LENGTH;
    tank.wheel_diameter = SUSPENDEDTANK_WHEEL_DIAMETER;
    tank.correction_factor = SUSPENDEDTANK_CORRECITION_FACTOR;
    tank.motor_type = MOTOR_TYPE_JGB3865_520R45;
  }else if (type == TANK_CHASSIS) {
    tank.shaft_length = TANK_SHAFT_LENGTH;
    tank.wheel_diameter = TANK_WHEEL_DIAMETER;
    tank.correction_factor = TANK_CORRECITION_FACTOR;
    tank.motor_type = MOTOR_TYPE_JGB37_528R131;
  }
  tank.go_forward_l_offset = 0;
  tank.go_forward_r_offset = 0;
  tank.go_back_l_offset = 0;
  tank.go_back_r_offset = 0;
  motor.begin();
}


/*
mode = 1 -> GO_FORWARD
wheel = 1 ：go_forward_l_offset (rps)
wheel = 2 ：go_forward_r_offset (rps)

mode = 2 -> GO_BACK
wheel = 1 ：go_back_l_offset (rps)
wheel = 2 ：go_back_r_offset (rps)
*/
void Tank::set_offset(uint8_t mode, uint8_t wheel, float offset){
  if(mode == 1){
    if(wheel == 1){
      tank.go_forward_l_offset = offset;
    }else if (wheel == 2) {
      tank.go_forward_r_offset = offset;
    }
  }else if(mode == 2){
    if(wheel == 1){
      tank.go_back_l_offset = -offset;
    }else if (wheel == 2) {
      tank.go_back_r_offset = -offset;
    }
  }
}

/* vx:mm/s omega:rad/s */
void Tank::move(float vx, float omega)
{
  tank.v_l = vx - omega * tank.shaft_length / 2.0f;
  tank.v_r = vx + omega * tank.shaft_length / 2.0f;
  tank.rps_l = linear_speed_to_rps(&tank, tank.v_l);
  tank.rps_r = linear_speed_to_rps(&tank, tank.v_r);

  if(vx > 150 && omega == 0){
    tank.rps_l += tank.go_forward_l_offset;
    tank.rps_r += tank.go_forward_r_offset;
  }else if(vx < -150 && omega == 0){
    tank.rps_l -= tank.go_back_l_offset;
    tank.rps_r -= tank.go_back_r_offset;
  }

  motor.set_speed(tank.motor_type, 1, 0, tank.rps_l);
  motor.set_speed(tank.motor_type, 2, 0, tank.rps_r);
}

void Tank::drive(float left_mm_s, float right_mm_s)
{
  tank.v_l = left_mm_s;
  tank.v_r = right_mm_s;
  tank.rps_l = linear_speed_to_rps(&tank, tank.v_l);
  tank.rps_r = linear_speed_to_rps(&tank, tank.v_r);
  motor.set_speed(tank.motor_type, 1, 0, tank.rps_l);
  motor.set_speed(tank.motor_type, 2, 0, tank.rps_r);
}

void Tank::stop(void)
{
  tank.v_l = 0.0f;
  tank.v_r = 0.0f;
  tank.rps_l = 0.0f;
  tank.rps_r = 0.0f;
  /* 开环 PWM 置 0，避免闭环零速保持时电机啸叫。 */
  motor.set_speed(tank.motor_type, 1, 1, 0.0f);
  motor.set_speed(tank.motor_type, 2, 1, 0.0f);
}

void Tank::set_velocity_radius(float linear, float r,  bool insitu)
{
  if(insitu){
    float angule_rate = linear / r;
    move(0, angule_rate);
  }else{
    float angule_rate = linear / r;
    move(linear, angule_rate);
  }
}

float Tank::get_right_wheel_speed_result(void){
  return tank.rps_l;
}

float Tank::get_left_wheel_speed_result(void){
  return tank.rps_r;
}
