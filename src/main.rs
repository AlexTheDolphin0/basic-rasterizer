mod geometry3d;
mod math;
mod projection;
mod screenspace;

use std::{f64::consts::PI, time::SystemTime};

use color::{AlphaColor, Hsl, Srgb};
use minifb::{Key, Window, WindowOptions};

use crate::{
    geometry3d::{
        cubegen::cube, model::Model, quaternion::Quaternion, scene_object::SceneObject,
        transform::Transform,
    },
    projection::point::Point,
    screenspace::{pixel::Pixel, triangle::Triangle},
};

const CLIPPING_Z_VAL: f64 = 1.0;
const FOV: f64 = 90.0;
const WIDTH: usize = 640;
const HEIGHT: usize = 400;
fn main() {
    let default_shape: Model = cube() * 2.0 - Point::new([1.0, 1.0, 1.0]);
    let logical_pixel_size = 1.0 / f64::tan(FOV * PI / 360.0);
    let mut scene_objects: Vec<SceneObject> = vec![];
    let mut latest_object: SceneObject = SceneObject {
        model: default_shape.clone(),
        transform: Transform {
            position: Point::<3>::new([10.0, 0.0, 0.0]),
            orientation: Quaternion::ONE,
        },
    };
    let mut shape_colors = vec![];
    for _ in 0..(&latest_object).model.triangles.len() {
        shape_colors.push(
            (AlphaColor::new([
                rand::random_range(0.0..360.0),
                rand::random_range(50.0..90.0),
                rand::random_range(30.0..70.0),
                1.0,
            ]) as AlphaColor<Hsl>)
                .to_rgba8()
                .to_u32(),
        )
    }
    let color: AlphaColor<Srgb> = AlphaColor::new([0.0, 0.0, 0.0, 0.0]);
    let mut window = Window::new(
        "Test - ESC to exit",
        WIDTH,
        HEIGHT,
        WindowOptions {
            resize: true,
            borderless: true,
            transparency: true,
            ..Default::default()
        },
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    // Limit to max ~60 fps update rate
    window.set_target_fps(120);
    let mut prev_time = SystemTime::now();
    let mut screen_color = color;
    let mut triangle_color: AlphaColor<Srgb> = AlphaColor::new([0.0, 0.0, 0.0, 1.0]);
    let mut triangles: Vec<Triangle> = vec![];
    let mut triangle_creation_buffer: Vec<Pixel> = vec![];
    let mut mouse_previously_down = false;
    let mut space_previously_down = false;
    while window.is_open() && !window.is_key_down(Key::Escape) {
        {
            let projection_matrix = mat![
                [0.0, 0.0],
                [window.get_size().0 as f64 * logical_pixel_size, 0.0],
                [0.0, window.get_size().0 as f64 * logical_pixel_size],
            ];
            let delta_time = prev_time.elapsed().unwrap().as_secs_f64();
            prev_time = SystemTime::now();
            let render_mode = if window.is_key_down(Key::F1) {
                RenderMode::DEPTH
            } else {
                RenderMode::DEFAULT
            };
            {
                if window.is_key_down(Key::Space) {
                    if !space_previously_down {
                        scene_objects.push(latest_object.clone());
                        for _ in 0..(&latest_object).model.triangles.len() {
                            shape_colors.push(
                                (AlphaColor::new([
                                    rand::random_range(0.0..360.0),
                                    rand::random_range(50.0..90.0),
                                    rand::random_range(30.0..70.0),
                                    1.0,
                                ]) as AlphaColor<Hsl>)
                                    .to_rgba8()
                                    .to_u32(),
                            )
                        }
                        latest_object = SceneObject {
                            model: default_shape.clone(),
                            transform: Transform {
                                position: Point::<3>::new([10.0, 0.0, 0.0]),
                                orientation: Quaternion::ONE,
                            },
                        };
                        space_previously_down = true;
                    }
                } else {
                    space_previously_down = false;
                }
                if window.is_key_down(Key::Q) {
                    latest_object.transform.orientation *=
                        Quaternion::exp(Quaternion::I * delta_time);
                    latest_object.transform.orientation =
                        latest_object.transform.orientation.normalize();
                }
                if window.is_key_down(Key::E) {
                    latest_object.transform.orientation *=
                        Quaternion::exp(Quaternion::I * -delta_time);
                    latest_object.transform.orientation =
                        latest_object.transform.orientation.normalize();
                }
                if window.is_key_down(Key::W) {
                    latest_object.transform.orientation *=
                        Quaternion::exp(Quaternion::J * delta_time);
                    latest_object.transform.orientation =
                        latest_object.transform.orientation.normalize();
                }
                if window.is_key_down(Key::S) {
                    latest_object.transform.orientation *=
                        Quaternion::exp(Quaternion::J * -delta_time);
                    latest_object.transform.orientation =
                        latest_object.transform.orientation.normalize();
                }
                if window.is_key_down(Key::D) {
                    latest_object.transform.orientation *=
                        Quaternion::exp(Quaternion::K * delta_time);
                    latest_object.transform.orientation =
                        latest_object.transform.orientation.normalize();
                }
                if window.is_key_down(Key::A) {
                    latest_object.transform.orientation *=
                        Quaternion::exp(Quaternion::K * -delta_time);
                    latest_object.transform.orientation =
                        latest_object.transform.orientation.normalize();
                }
                if window.is_key_down(Key::Up) {
                    latest_object.transform.position -=
                        Point::new([0.0, 0.0, 1.0]) * (delta_time * 3.0);
                }
                if window.is_key_down(Key::Down) {
                    latest_object.transform.position +=
                        Point::new([0.0, 0.0, 1.0]) * (delta_time * 3.0);
                }
                if window.is_key_down(Key::Left) {
                    latest_object.transform.position -=
                        Point::new([0.0, 1.0, 0.0]) * (delta_time * 3.0);
                }
                if window.is_key_down(Key::Right) {
                    latest_object.transform.position +=
                        Point::new([0.0, 1.0, 0.0]) * (delta_time * 3.0);
                }
                if window.is_key_down(Key::LeftBracket) {
                    latest_object.transform.position -=
                        Point::new([1.0, 0.0, 0.0]) * (delta_time * 3.0);
                }
                if window.is_key_down(Key::RightBracket) {
                    latest_object.transform.position +=
                        Point::new([1.0, 0.0, 0.0]) * (delta_time * 3.0);
                }
            }
            //println!("{}", latest_object.transform.orientation);
            let mut buffer: Vec<u32> = vec![0; window.get_size().0 * window.get_size().1];
            let mut depth_buffer: Vec<f64> = vec![0.0; window.get_size().0 * window.get_size().1];
            // screen_color = screen_color.map_hue(|h| (h + 10. * delta_time.as_secs_f32()) % 360.);
            //triangle_color = triangle_color.map_hue(|h| (h + 10. * delta_time) % 360.);

            let screen_color_u8 = screen_color.to_rgba8().to_u32();
            let triangle_color_u8 = triangle_color.to_rgba8().to_u32();
            if window.get_mouse_down(minifb::MouseButton::Left) && !mouse_previously_down {
                match window.get_mouse_pos(minifb::MouseMode::Pass) {
                    Some(pos) => {
                        triangle_creation_buffer.push(Pixel {
                            x: pos.0 as i64,
                            y: pos.1 as i64,
                        });
                        mouse_previously_down = true;
                        if triangle_creation_buffer.len() == 3 {
                            let points = (
                                triangle_creation_buffer.pop().unwrap(),
                                triangle_creation_buffer.pop().unwrap(),
                                triangle_creation_buffer.pop().unwrap(),
                            );

                            triangles.push(Triangle(points.2, points.1, points.0));
                        }
                    }
                    _ => (),
                }
            } else if !window.get_mouse_down(minifb::MouseButton::Left) {
                mouse_previously_down = false;
            }
            for i in 0..buffer.len() {
                buffer[i] = screen_color_u8;
            }
            let mut screen_triangles: Vec<(Triangle, (f64, f64, f64))> = vec![];
            let screen_center = Pixel {
                x: window.get_size().0 as i64 / 2,
                y: window.get_size().1 as i64 / 2,
            };
            for shape in scene_objects.iter() {
                for points in shape.model.triangles.iter() {
                    let transformed_points = [
                        shape.transform.transform_point(points[0]),
                        shape.transform.transform_point(points[1]),
                        shape.transform.transform_point(points[2]),
                    ];
                    let perspective_points = [
                        transformed_points[0] / transformed_points[0][0],
                        transformed_points[1] / transformed_points[1][0],
                        transformed_points[2] / transformed_points[2][0],
                    ];
                    let projected_points: [Point<2>; 3] = [
                        projection_matrix * perspective_points[0],
                        projection_matrix * perspective_points[1],
                        projection_matrix * perspective_points[2],
                    ];
                    screen_triangles.push((
                        Triangle(
                            Pixel::from_point(projected_points[0]) + screen_center,
                            Pixel::from_point(projected_points[1]) + screen_center,
                            Pixel::from_point(projected_points[2]) + screen_center,
                        ),
                        (
                            transformed_points[0][0],
                            transformed_points[1][0],
                            transformed_points[2][0],
                        ),
                    ));
                }
            }

            for points in latest_object.model.triangles.iter() {
                let transformed_points = [
                    latest_object.transform.transform_point(points[0]),
                    latest_object.transform.transform_point(points[1]),
                    latest_object.transform.transform_point(points[2]),
                ];
                let perspective_points = [
                    transformed_points[0] / transformed_points[0][0],
                    transformed_points[1] / transformed_points[1][0],
                    transformed_points[2] / transformed_points[2][0],
                ];
                let projected_points: [Point<2>; 3] = [
                    projection_matrix * perspective_points[0],
                    projection_matrix * perspective_points[1],
                    projection_matrix * perspective_points[2],
                ];
                screen_triangles.push((
                    Triangle(
                        Pixel::from_point(projected_points[0]) + screen_center,
                        Pixel::from_point(projected_points[1]) + screen_center,
                        Pixel::from_point(projected_points[2]) + screen_center,
                    ),
                    (
                        transformed_points[0][0],
                        transformed_points[1][0],
                        transformed_points[2][0],
                    ),
                ));
            }
            for triangle in &triangles {
                for location in triangle.bounding_box(window.get_size()) {
                    let pixel = Pixel {
                        x: location.0 as i64,
                        y: location.1 as i64,
                    };
                    if triangle.is_pixel_inside(pixel) {
                        buffer[pixel.to_index(window.get_size())] = triangle_color_u8;
                    }
                }
            }

            for i in 0..(&screen_triangles).len() {
                let triangle = (&screen_triangles)[i].0;
                let depth_map = (&screen_triangles)[i].1;
                for location in triangle.bounding_box(window.get_size()) {
                    let pixel = Pixel {
                        x: location.0 as i64,
                        y: location.1 as i64,
                    };
                    if triangle.is_pixel_inside(pixel) {
                        let index = pixel.to_index(window.get_size());
                        let depth = triangle.interpolate_depth(depth_map, pixel);
                        if depth_buffer[index] == 0.0 || depth_buffer[index] > depth {
                            depth_buffer[index] = depth;
                            match render_mode {
                                RenderMode::DEPTH => {
                                    let brightness = 255 - (((depth - 10.0) * 50.0) as u8 as u32);
                                    buffer[index] = 0xFF000000
                                        | brightness << 16
                                        | brightness << 8
                                        | brightness;
                                }
                                RenderMode::DEFAULT => {
                                    buffer[index] = shape_colors[i];
                                }
                            }
                        }
                    }
                }
            }
            // We unwrap here as we want this code to exit if it fails. Real applications may want to handle this in a different way
            window
                .update_with_buffer(&buffer, window.get_size().0, window.get_size().1)
                .unwrap();
        }
    }
}
enum RenderMode {
    DEFAULT,
    DEPTH,
}
